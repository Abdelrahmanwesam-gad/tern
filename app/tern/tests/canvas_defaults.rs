//! Canvas defaults are picked up from disk for new blocks, not applied as a
//! theme to existing ones.

#![cfg(desktop)]

use std::fs;

use stencil_canvas::{
	editor::{EraseMode, Tool},
	ink::Brush,
	model::{Color, Dash, FillStyle, Kind, Look, Meta, Paper, Pen, Snapshot, Swatch},
};
use stencil_harness::{Session, Viewport};
use tern::{
	session::{Pane, file::Where},
	settings::Settings,
	view::{Tern, canvas},
};

fn run(s: &mut Session<Tern>, line: &str) {
	s.control(line).0.unwrap_or_else(|e| panic!("{line}: {e}"));
}

fn focused(s: &mut Session<Tern>) -> u64 {
	canvas::focused(s.app()).expect("focused canvas")
}

fn snapshot(s: &mut Session<Tern>, id: u64) -> Snapshot {
	canvas::editor(s.app(), id)
		.expect("open canvas")
		.doc()
		.snapshot()
}

#[test]
fn canvas_defaults_seed_new_documents_and_keep_the_existing_ones() {
	let dir = tempfile::tempdir().expect("profile");
	let args = vec![String::from("--dir"), dir.path().display().to_string()];
	let mut s = Session::<Tern>::new(args).expect("headless GPU");
	s.open(
		"canvas-defaults",
		dir.path().to_path_buf(),
		Viewport { width: 1280.0, height: 800.0, scale: 1.0 },
		false,
		"",
	)
	.expect("Tern boots");
	run(&mut s, "ready");
	run(&mut s, "canvas new");
	let old = focused(&mut s);
	assert_eq!(snapshot(&mut s, old).meta, Meta { look: Look::Sketch, paper: Paper::Dots });
	assert_eq!(canvas::editor(s.app(), old).unwrap().tool(), Tool::Select);

	let config = dir.path().join("settings.json");
	fs::write(
		&config,
		r##"{
		"canvas": {
			"look": "clean", "paper": "none",
			"tools": {
				"start_tool": "draw", "pen_brush": "monoline", "pen_color": "@1", "pen_width": 2.5,
				"highlighter_color": "@6", "highlighter_width": 12,
				"eraser_size": 32, "eraser_mode": "partial",
				"shape_color": "@8", "shape_width": 3, "shape_dash": "dashed",
				"shape_fill": "#f6d280", "shape_fill_style": "pattern", "shape_opacity": 0.5
			}
		}
	}"##,
	)
	.expect("write settings");
	s.app().session.settings = Settings::load_from(dir.path());
	run(&mut s, "canvas new");
	let configured = focused(&mut s);
	assert_eq!(snapshot(&mut s, configured).meta, Meta { look: Look::Clean, paper: Paper::None });
	assert_eq!(snapshot(&mut s, old).meta, Meta { look: Look::Sketch, paper: Paper::Dots });
	assert_eq!(canvas::editor(s.app(), old).unwrap().tool(), Tool::Select);

	// No explicit tool selection before the first stroke.
	run(&mut s, "canvas draw 40,125 90,120 175,125 230,121");
	run(&mut s, "canvas tool highlight");
	run(&mut s, "canvas draw 40,195 120,192 210,196");
	run(&mut s, "canvas rect 70 245 100 80");
	let drawn = snapshot(&mut s, configured);
	let (pen, marker, shape) = (
		drawn
			.shapes
			.iter()
			.find_map(|s| match &s.kind {
				Kind::Ink(i) if i.pen == Pen::Ink => Some((i, s.opacity)),
				_ => None,
			})
			.expect("starting tool drew an ink stroke"),
		drawn
			.shapes
			.iter()
			.find_map(|s| match &s.kind {
				Kind::Ink(i) if i.pen == Pen::Highlighter => Some(i),
				_ => None,
			})
			.expect("highlighter drew a stroke"),
		drawn
			.shapes
			.iter()
			.find_map(|s| match &s.kind {
				Kind::Geo(g) => Some((g, s.opacity)),
				_ => None,
			})
			.expect("shape tool drew a rectangle"),
	);
	assert_eq!(
		(pen.0.color, pen.0.size, Brush::of(pen.0), pen.1),
		(Color::Swatch(Swatch::RED), 2.5, Some(Brush::Monoline), 1.0)
	);
	assert_eq!((marker.color, marker.size), (Color::Swatch(Swatch::CYAN), 36.0));
	assert_eq!(
		(shape.0.stroke.color, shape.0.stroke.width, shape.0.stroke.dash),
		(Color::Swatch(Swatch::BLUE), 3.0, Dash::Dashed)
	);
	assert_eq!(
		(shape.0.fill, shape.0.fill_style, shape.1),
		(Some("#f6d280".parse().unwrap()), FillStyle::Pattern, 0.5)
	);
	{
		let editor = canvas::editor(s.app(), configured).unwrap();
		assert_eq!((editor.style().eraser, editor.style().erase), (32.0, EraseMode::Partial));
	}
	run(&mut s, "canvas tool eraser");
	run(&mut s, "canvas draw 135,95 135,150");
	let pieces = snapshot(&mut s, configured)
		.shapes
		.into_iter()
		.filter(|s| matches!(&s.kind, Kind::Ink(i) if i.pen == Pen::Ink))
		.count();
	assert_eq!(pieces, 2, "the eraser split the stroke rather than deleting the object");

	run(&mut s, "canvas look mono");
	run(&mut s, "canvas wait");
	let app = s.app();
	let host = app.session.current_host();
	let block = app.session.pane(configured).and_then(Pane::canvas).unwrap();
	let restored = serde_json::from_slice(&serde_json::to_vec(block).unwrap()).unwrap();
	assert!(canvas::close_block(app, configured));

	// Load a partial preference file again as a later launch would.
	fs::write(config, r#"{"canvas":{"paper":"lines"}}"#).expect("replace settings");
	s.app().session.settings = Settings::load_from(dir.path());
	run(&mut s, "canvas new");
	let next = focused(&mut s);
	assert_eq!(snapshot(&mut s, next).meta, Meta { look: Look::Sketch, paper: Paper::Lines });
	assert_eq!(canvas::editor(s.app(), next).unwrap().tool(), Tool::Select);

	let reopened = s
		.app()
		.session
		.open_canvas(host, restored, Where::Beside)
		.unwrap();
	s.app().render();
	run(&mut s, "canvas wait");
	assert_eq!(snapshot(&mut s, reopened).meta, Meta { look: Look::Mono, paper: Paper::None });
	assert_eq!(canvas::editor(s.app(), reopened).unwrap().tool(), Tool::Draw);

	let mut file = drawn;
	file.meta = Meta { look: Look::Clean, paper: Paper::Grid };
	canvas::import(s.app(), "drawn.stx", &file.to_json());
	run(&mut s, "canvas wait");
	let imported = focused(&mut s);
	assert_eq!(snapshot(&mut s, imported).meta, file.meta);

	run(&mut s, "prefs canvas");
	run(&mut s, r#"click "[data-canvas-setting='pen-width'] input""#);
	run(&mut s, "key Meta+a");
	run(&mut s, r#"type "6.25""#);
	run(&mut s, "key Enter");
	run(&mut s, "wait 500");
	run(&mut s, "prefs close");
	run(&mut s, "canvas new");
	let from_prefs = focused(&mut s);
	run(&mut s, "canvas tool draw");
	run(&mut s, "canvas draw 40,125 90,120 175,125 230,121");
	let from_prefs = snapshot(&mut s, from_prefs);
	assert!(
		from_prefs
			.shapes
			.iter()
			.any(|s| matches!(&s.kind, Kind::Ink(i) if i.size == 6.25))
	);
}
