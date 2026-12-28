//! Defaults captured when Tern creates a canvas (Settings › Canvas).

use serde::{Deserialize, Serialize};
use stencil_canvas::{
	editor::{Command, EraseMode, InkAppearance, Style, Tool},
	ink::Brush,
	model::{Color, Dash, FillStyle, Look, Paper},
};
use stencil_settings::settings;

/// Width settings shared by the pen and highlighter controls.
pub const INK_WIDTH_RANGE: (f32, f32) = (0.5, 96.0);
/// Eraser diameters in view pixels.
pub const ERASER_SIZE_RANGE: (f32, f32) = (4.0, 96.0);
/// Shape outline widths in canvas units.
pub const SHAPE_WIDTH_RANGE: (f32, f32) = (0.5, 32.0);

/// Appearance and tools for newly created blank canvases.
#[settings]
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CanvasDefaults {
	/// The look of new canvases: clean, mono or sketch.
	pub look:  Look,
	/// The background: dots, grid, lines or none (blank).
	pub paper: Paper,
	/// The starting tool and styles of the drawing tools.
	#[section]
	pub tools: CanvasTools,
}

/// The starting tool and styles saved with a canvas block, independent of later
/// settings changes.
#[settings]
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CanvasTools {
	/// The active tool, named like a canvas shortcut without its `tool_` prefix.
	#[serde(with = "tool_name")]
	pub start_tool: Tool,
	/// The Draw tool's brush: pen, monoline or fountain.
	pub pen_brush: Brush,
	/// The Draw tool's ink color; unset uses standard canvas ink.
	pub pen_color: Option<Color>,
	/// The Draw tool's stroke diameter in canvas units.
	pub pen_width: f32 = Style::default().ink,
	/// The Highlighter tool's ink color.
	pub highlighter_color: Color = Style::default().marker,
	/// The Highlighter tool's width setting before the marker's width multiplier.
	pub highlighter_width: f32 = Style::default().highlighter,
	/// The eraser's diameter in view pixels.
	pub eraser_size: f32 = Style::default().eraser,
	/// The eraser removes whole objects or only the ink it passes over.
	pub eraser_mode: EraseMode,
	/// Shape outline color; unset uses standard canvas ink.
	pub shape_color: Option<Color>,
	/// Shape outline width in canvas units.
	pub shape_width: f32 = Style::default().width,
	/// Shape outline pattern: solid, dashed or dotted.
	pub shape_dash: Dash,
	/// Shape fill color; unset leaves the inside clear.
	pub shape_fill: Option<Color>,
	/// How a shape's fill paints: solid, semi (paper) or pattern.
	pub shape_fill_style: FillStyle,
	/// Shape opacity, from 0 to 1.
	pub shape_opacity: f32 = Style::default().opacity,
}

impl CanvasTools {
	/// Whether the block can omit these preferences when saving its state.
	pub fn is_default(&self) -> bool {
		*self == Self::default()
	}

	/// Keeps widths and opacity in the same ranges as the Settings controls.
	pub(super) fn clamp(&mut self) {
		self.pen_width = self.pen_width.clamp(INK_WIDTH_RANGE.0, INK_WIDTH_RANGE.1);
		self.highlighter_width = self
			.highlighter_width
			.clamp(INK_WIDTH_RANGE.0, INK_WIDTH_RANGE.1);
		self.eraser_size = self
			.eraser_size
			.clamp(ERASER_SIZE_RANGE.0, ERASER_SIZE_RANGE.1);
		self.shape_width = self
			.shape_width
			.clamp(SHAPE_WIDTH_RANGE.0, SHAPE_WIDTH_RANGE.1);
		self.shape_opacity = self.shape_opacity.clamp(0.0, 1.0);
	}

	/// The initial editor style, without applying it to any existing shape.
	pub fn style(self) -> Style {
		let mut style = Style::default();
		// Unconfigured canvases keep the toolbar's shared paint.
		if self.pen_color.is_some()
			|| self.shape_color.is_some()
			|| self.shape_fill.is_some()
			|| self.shape_fill_style != style.fill_style
			|| self.shape_opacity != style.opacity
		{
			style.ink_appearance = Some(InkAppearance {
				color: self.pen_color.unwrap_or(style.color),
				..style.ink_appearance()
			});
		}
		style.color = self.shape_color.unwrap_or(style.color);
		style.brush = self.pen_brush;
		style.ink = self.pen_width;
		style.marker = self.highlighter_color;
		style.highlighter = self.highlighter_width;
		style.eraser = self.eraser_size;
		style.erase = self.eraser_mode;
		style.width = self.shape_width;
		style.dash = self.shape_dash;
		style.fill = self.shape_fill;
		style.fill_style = self.shape_fill_style;
		style.opacity = self.shape_opacity;
		style
	}
}

mod tool_name {
	use serde::{Deserializer, Serializer, de::Error};

	use super::{Command, Deserialize, Tool};

	pub(super) fn serialize<S: Serializer>(tool: &Tool, s: S) -> Result<S::Ok, S::Error> {
		let id = Command::Tool(*tool).id();
		s.serialize_str(id.strip_prefix("tool_").expect("tool command id"))
	}

	pub(super) fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Tool, D::Error> {
		let name = <std::borrow::Cow<'de, str>>::deserialize(d)?;
		match Command::from_id(&format!("tool_{name}")) {
			Some(Command::Tool(tool)) => Ok(tool),
			_ => Err(D::Error::custom(format_args!("unknown canvas tool {name:?}"))),
		}
	}
}
