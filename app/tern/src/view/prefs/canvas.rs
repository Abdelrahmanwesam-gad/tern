//! Settings for newly created blank canvases.

use std::borrow::Cow;

use stencil_canvas::{
	editor::{Command, EraseMode},
	ink::Brush,
	label as cv,
	model::{Color, Dash, FillStyle, Look, Paper},
};
use stencil_i18n::tr;
use stencil_kit::prefs::{self as kit, choice, row, section};
use stencil_ui::{Document, Event, Key, NodeId, Tag, ui};

use super::{At, TernPrefsModel, with_model};
use crate::settings::{
	Settings,
	canvas::{CanvasDefaults, CanvasTools, ERASER_SIZE_RANGE, INK_WIDTH_RANGE, SHAPE_WIDTH_RANGE},
};

/// The text fields update in place as they are edited, without rebuilding the
/// page.
pub(super) fn discrete(settings: CanvasDefaults) -> CanvasDefaults {
	let CanvasTools { start_tool, pen_brush, eraser_mode, shape_dash, shape_fill_style, .. } =
		settings.tools;
	CanvasDefaults {
		tools: CanvasTools {
			start_tool,
			pen_brush,
			eraser_mode,
			shape_dash,
			shape_fill_style,
			..CanvasTools::default()
		},
		..settings
	}
}

/// Builds the page with the same grouped rows as other Settings pages.
pub(super) fn build(doc: &mut Document, prefs: kit::Prefs, model: &mut TernPrefsModel) {
	let sec = section(doc, prefs, &tr!("prefs.pages.appearance_title"));
	let mut form = Form { doc, prefs, model, sec };
	form.choose(
		"look",
		&cv("chrome.look"),
		&[
			(Look::Clean, cv("chrome.clean")),
			(Look::Mono, cv("chrome.mono")),
			(Look::Sketch, cv("chrome.sketch")),
		],
		|s| s.canvas.look,
		|s, v| s.canvas.look = v,
	);
	form.choose(
		"paper",
		&cv("chrome.paper"),
		&[
			(Paper::Dots, cv("chrome.dots")),
			(Paper::Grid, cv("chrome.grid")),
			(Paper::Lines, cv("chrome.lines")),
			(Paper::None, cv("chrome.blank")),
		],
		|s| s.canvas.paper,
		|s, v| s.canvas.paper = v,
	);

	form.sec = section(form.doc, prefs, &tr!("prefs.canvas.drawing_tools"));
	let tools = Command::ALL
		.iter()
		.filter_map(|&command| match command {
			Command::Tool(tool) => Some((tool, command.label())),
			_ => None,
		})
		.collect::<Vec<_>>();
	form.choose(
		"start-tool",
		&tr!("prefs.canvas.start_tool"),
		&tools,
		|s| s.canvas.tools.start_tool,
		|s, v| s.canvas.tools.start_tool = v,
	);
	form.choose(
		"pen-brush",
		&cv("chrome.pen_type"),
		&[
			(Brush::Pen, cv("chrome.pen")),
			(Brush::Monoline, cv("chrome.monoline")),
			(Brush::Fountain, cv("chrome.fountain_pen")),
		],
		|s| s.canvas.tools.pen_brush,
		|s, v| s.canvas.tools.pen_brush = v,
	);
	form.color(
		"pen-color",
		&tr!("prefs.canvas.pen_color"),
		&tr!("prefs.canvas.color_ink_hint"),
		|t| t.pen_color,
		|t, v| t.pen_color = v,
	);
	form.number("pen-width", &tr!("prefs.canvas.pen_width"), INK_WIDTH_RANGE, false, |t| {
		&mut t.pen_width
	});
	form.color(
		"highlighter-color",
		&tr!("prefs.canvas.highlighter_color"),
		&tr!("prefs.canvas.color_default_hint"),
		|t| Some(t.highlighter_color),
		|t, v| t.highlighter_color = v.unwrap_or_else(|| CanvasTools::default().highlighter_color),
	);
	form.number(
		"highlighter-width",
		&tr!("prefs.canvas.highlighter_width"),
		INK_WIDTH_RANGE,
		false,
		|t| &mut t.highlighter_width,
	);
	form.number("eraser-size", &tr!("prefs.canvas.eraser_size"), ERASER_SIZE_RANGE, true, |t| {
		&mut t.eraser_size
	});
	form.choose(
		"eraser-mode",
		&tr!("prefs.canvas.eraser_mode"),
		&[(EraseMode::Object, cv("chrome.object")), (EraseMode::Partial, cv("chrome.partial"))],
		|s| s.canvas.tools.eraser_mode,
		|s, v| s.canvas.tools.eraser_mode = v,
	);

	form.sec = section(form.doc, prefs, &tr!("prefs.canvas.shapes"));
	form.color(
		"shape-color",
		&tr!("prefs.canvas.stroke_color"),
		&tr!("prefs.canvas.color_ink_hint"),
		|t| t.shape_color,
		|t, v| t.shape_color = v,
	);
	form.number("shape-width", &tr!("prefs.canvas.stroke_width"), SHAPE_WIDTH_RANGE, false, |t| {
		&mut t.shape_width
	});
	form.choose(
		"shape-dash",
		&cv("chrome.dash"),
		&[
			(Dash::Solid, cv("chrome.solid")),
			(Dash::Dashed, cv("chrome.dashed")),
			(Dash::Dotted, cv("chrome.dotted")),
		],
		|s| s.canvas.tools.shape_dash,
		|s, v| s.canvas.tools.shape_dash = v,
	);
	form.color(
		"shape-fill",
		&tr!("prefs.canvas.fill_color"),
		&tr!("prefs.canvas.color_fill_hint"),
		|t| t.shape_fill,
		|t, v| t.shape_fill = v,
	);
	form.choose(
		"shape-fill-style",
		&tr!("prefs.canvas.fill_style"),
		&[
			(FillStyle::Solid, cv("chrome.solid_fill")),
			(FillStyle::Semi, cv("chrome.semi_fill")),
			(FillStyle::Pattern, cv("chrome.pattern_fill")),
		],
		|s| s.canvas.tools.shape_fill_style,
		|s, v| s.canvas.tools.shape_fill_style = v,
	);
	form.number("shape-opacity", &cv("chrome.opacity"), (0.0, 1.0), false, |t| &mut t.shape_opacity);
}

struct Form<'a> {
	doc:   &'a mut Document,
	prefs: kit::Prefs,
	model: &'a mut TernPrefsModel,
	sec:   NodeId,
}

impl Form<'_> {
	fn choose<T: Copy + PartialEq + 'static>(
		&mut self,
		key: &str,
		label: &str,
		options: &[(T, Cow<'static, str>)],
		get: kit::Get<Settings, T>,
		set: kit::Set<Settings, T>,
	) {
		let options = options
			.iter()
			.map(|(value, name)| (*value, name.as_ref()))
			.collect::<Vec<_>>();
		let ctl = choice(self.doc, self.prefs, self.model, self.sec, label, "", &options, get, set);
		self
			.doc
			.set_attr(ctl, "data-canvas-setting", key.to_owned());
		if let Some(row) = self.doc.parent(ctl) {
			let mut query = String::from(label);
			for (_, name) in options {
				query.push(' ');
				query.push_str(name);
			}
			self
				.doc
				.set_attr(row, "data-q", stencil_i18n::search_key(&query));
		}
	}

	fn number(
		&mut self,
		key: &str,
		label: &str,
		(min, max): (f32, f32),
		pixels: bool,
		field: fn(&mut CanvasTools) -> &mut f32,
	) {
		let hint = if pixels {
			tr!("prefs.canvas.range_pixels", min = min, max = max)
		} else {
			tr!("prefs.canvas.range", min = min, max = max)
		};
		self.field(
			key,
			label,
			&hint,
			"",
			move |mut t| field(&mut t).to_string(),
			move |t, text| {
				let value = if text.contains(',') {
					text.replace(',', ".").parse::<f32>()
				} else {
					text.parse::<f32>()
				};
				let Some(value) = value.ok().filter(|v| (min..=max).contains(v)) else {
					return false;
				};
				*field(t) = value;
				true
			},
		);
	}

	fn color(
		&mut self,
		key: &str,
		label: &str,
		hint: &str,
		get: fn(CanvasTools) -> Option<Color>,
		set: fn(&mut CanvasTools, Option<Color>),
	) {
		self.field(
			key,
			label,
			hint,
			&tr!("prefs.canvas.color_placeholder"),
			move |t| get(t).map_or_else(String::new, |c| c.to_string()),
			move |t, text| {
				if text.is_empty() {
					set(t, None);
				} else if let Ok(color) = text.parse() {
					set(t, Some(color));
				} else {
					return false;
				}
				true
			},
		);
	}

	/// Like the other checked Settings fields, keep the last valid value,
	/// mark an invalid edit, and restore the saved representation on blur.
	fn field(
		&mut self,
		key: &str,
		label: &str,
		hint: &str,
		placeholder: &str,
		show: impl Fn(CanvasTools) -> String + 'static,
		apply: impl Fn(&mut CanvasTools, &str) -> bool + 'static,
	) {
		let prefs = self.prefs;
		let doc = &mut *self.doc;
		let ctl = row(doc, prefs, self.sec, label, hint);
		doc.set_attr(ctl, "data-canvas-setting", key.to_owned());
		let input = doc.create(Tag::Input);
		doc.append(ctl, input);
		let value = show(self.model.settings.canvas.tools);
		ui!(patch doc, input =>
			<input class="pf-in pf-db-num" autocomplete="off" spellcheck="false"
				aria-label={label.to_owned()} placeholder={placeholder.to_owned()}
				on:input={move |doc: &mut Document, ev: &mut Event| {
					let text = doc.input_value(ev.current).to_owned();
					let (valid, changed) = with_model(doc, prefs, |m| {
						let tools = &mut m.settings.canvas.tools;
						let old = *tools;
						let valid = apply(tools, text.trim());
						(valid, old != *tools)
					});
					doc.toggle_class(ev.current, "pf-db-bad", !valid);
					doc.set_attr(ev.current, "aria-invalid", (!valid).to_string());
					if changed {
						kit::save_soon::<TernPrefsModel>(doc, prefs, At::Client);
					}
				}}
				on:blur={move |doc: &mut Document, ev: &mut Event| {
					let value = with_model(doc, prefs, |m| show(m.settings.canvas.tools));
					doc.set_input_value(ev.current, &value);
					doc.remove_class(ev.current, "pf-db-bad");
					doc.remove_attr(ev.current, "aria-invalid");
				}}
				on:keydown={|doc: &mut Document, ev: &mut Event| {
					if ev.key == Some(Key::Enter) {
						ev.prevent();
						ev.stop();
						doc.blur();
					}
				}}/>
		);
		doc.set_input_value(input, &value);
	}
}
