//! egui front-end for PI Area Converter.

use std::sync::Arc;

use eframe::egui::epaint::text::VariationCoords;
use eframe::egui::{
    self, Align, Align2, Button, Color32, CornerRadius, FontData, FontDefinitions, FontFamily,
    FontId, FontTweak, Frame, Label, Layout, Margin, Response, RichText, Sense, Stroke, StrokeKind,
    TextEdit, TextWrapMode, Theme, ThemePreference, Ui, Vec2, pos2,
};
use pi_area_converter::{
    UnitSystem, convert, filter_numeric_input, format_number, parse_input, sanitize_numeric_input,
};

const INPUT_COUNT: usize = 4;
const SECTION_GAP: f32 = 16.0;
const FIELD_GAP: f32 = 10.0;
const FIELD_HEIGHT: f32 = 42.0;
const INPUT_COLUMN_HEIGHT: f32 = 64.0;
const CARD_HEIGHT: f32 = 74.0;

fn input_id(index: usize) -> egui::Id {
    egui::Id::unique(("pi-area-converter-input", index))
}

fn semibold_family() -> FontFamily {
    FontFamily::Name("Semibold".into())
}

/// Colours for one visual theme.
#[derive(Clone, Copy)]
struct Palette {
    bg: Color32,
    card: Color32,
    border: Color32,
    border_strong: Color32,
    text: Color32,
    muted: Color32,
    accent: Color32,
    accent_hover: Color32,
    accent_active: Color32,
    on_accent: Color32,
    segment_bg: Color32,
    segment_hover: Color32,
    button_bg: Color32,
    button_hover: Color32,
    input_bg: Color32,
    selection: Color32,
}

impl Palette {
    fn for_dark(dark: bool) -> Self {
        if dark {
            Self {
                bg: Color32::from_rgb(0x15, 0x15, 0x18),
                card: Color32::from_rgb(0x1E, 0x1E, 0x23),
                border: Color32::from_rgb(0x2E, 0x2E, 0x36),
                border_strong: Color32::from_rgb(0x45, 0x45, 0x50),
                text: Color32::from_rgb(0xF2, 0xF2, 0xF5),
                muted: Color32::from_rgb(0x9C, 0x9C, 0xA6),
                accent: Color32::from_rgb(0x3B, 0x82, 0xF6),
                accent_hover: Color32::from_rgb(0x5B, 0x96, 0xF8),
                accent_active: Color32::from_rgb(0x25, 0x63, 0xEB),
                on_accent: Color32::WHITE,
                segment_bg: Color32::from_rgb(0x22, 0x22, 0x28),
                segment_hover: Color32::from_rgb(0x2E, 0x2E, 0x36),
                button_bg: Color32::from_rgb(0x22, 0x22, 0x28),
                button_hover: Color32::from_rgb(0x2E, 0x2E, 0x36),
                input_bg: Color32::from_rgb(0x1B, 0x1B, 0x20),
                selection: Color32::from_rgb(0x2A, 0x45, 0x78),
            }
        } else {
            Self {
                bg: Color32::from_rgb(0xF4, 0xF4, 0xF7),
                card: Color32::WHITE,
                border: Color32::from_rgb(0xE4, 0xE4, 0xEA),
                border_strong: Color32::from_rgb(0xCF, 0xCF, 0xD8),
                text: Color32::from_rgb(0x1C, 0x1C, 0x1E),
                muted: Color32::from_rgb(0x6B, 0x6B, 0x75),
                accent: Color32::from_rgb(0x25, 0x63, 0xEB),
                accent_hover: Color32::from_rgb(0x3B, 0x82, 0xF6),
                accent_active: Color32::from_rgb(0x1D, 0x4E, 0xD8),
                on_accent: Color32::WHITE,
                segment_bg: Color32::from_rgb(0xE9, 0xE9, 0xEF),
                segment_hover: Color32::from_rgb(0xDE, 0xDE, 0xE7),
                button_bg: Color32::WHITE,
                button_hover: Color32::from_rgb(0xEC, 0xEC, 0xF2),
                input_bg: Color32::WHITE,
                selection: Color32::from_rgb(0xD3, 0xE2, 0xFF),
            }
        }
    }
}

pub struct AreaConverterApp {
    system: UnitSystem,
    inputs: [String; INPUT_COUNT],
    /// Field that should receive keyboard focus at the end of the next draw.
    pending_focus: Option<usize>,
}

impl AreaConverterApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        configure_context(&cc.egui_ctx);
        Self {
            system: UnitSystem::default(),
            inputs: std::array::from_fn(|_| String::new()),
            pending_focus: Some(0),
        }
    }

    fn reset(&mut self) {
        for input in &mut self.inputs {
            input.clear();
        }
        self.pending_focus = Some(0);
    }

    fn outputs(&self) -> [(&'static str, String); 3] {
        let values = std::array::from_fn(|index| parse_input(&self.inputs[index]));
        let conversion = convert(self.system, values);
        [
            ("M²", format_number(conversion.square_meters)),
            ("Ft²", format_number(conversion.square_feet)),
            ("Tsubo", format_number(conversion.tsubo)),
        ]
    }

    /// Implements the original form's key handling: Enter, Space and Right
    /// Arrow move to the next field; Backspace and Left Arrow move to the
    /// previous field when the current one is empty. Alt+Z (Option+Z on macOS)
    /// toggles the system; Alt+C / Option+C clears the inputs.
    fn handle_keyboard(&mut self, ctx: &egui::Context) {
        let (toggle_system, clear) = ctx.input_mut(|input| {
            (
                consume_alt_shortcut(input, egui::Key::Z),
                consume_alt_shortcut(input, egui::Key::C),
            )
        });
        if toggle_system {
            self.system = self.system.toggle();
        }
        if toggle_system || clear {
            self.reset();
        }

        // Regaining window focus puts the caret back into the first field.
        let window_activated = ctx.input(|input| {
            input
                .events
                .iter()
                .any(|event| matches!(event, egui::Event::WindowFocused(true)))
        });
        if window_activated {
            self.pending_focus = Some(0);
        }

        let Some(focused) =
            ctx.memory(|memory| (0..INPUT_COUNT).find(|&index| memory.has_focus(input_id(index))))
        else {
            return;
        };

        // Strip non-numeric characters from typed/pasted input before the
        // TextEdit sees the events, so invalid text is never rendered.
        let current = self.inputs[focused].clone();
        ctx.input_mut(|input| {
            for event in &mut input.events {
                match event {
                    egui::Event::Text(text) | egui::Event::Paste(text) => {
                        *text = filter_numeric_input(&current, text);
                    }
                    _ => {}
                }
            }
            input.events.retain(|event| match event {
                egui::Event::Text(text) | egui::Event::Paste(text) => !text.is_empty(),
                _ => true,
            });
        });

        let advance = ctx.input_mut(|input| {
            let advance = input.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
                || input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight)
                || input.consume_key(egui::Modifiers::NONE, egui::Key::Space);
            if advance {
                // Space moves to the next field instead of being typed.
                input
                    .events
                    .retain(|event| !matches!(event, egui::Event::Text(text) if text == " "));
            }
            advance
        });
        if advance {
            if focused + 1 < INPUT_COUNT {
                self.pending_focus = Some(focused + 1);
            }
            return;
        }

        if focused > 0 && self.inputs[focused].is_empty() {
            let go_back = ctx.input_mut(|input| {
                input.consume_key(egui::Modifiers::NONE, egui::Key::Backspace)
                    || input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft)
            });
            if go_back {
                self.pending_focus = Some(focused - 1);
            }
        }
    }

    fn draw(&mut self, ui: &mut Ui, pal: &Palette) {
        // Header: title, subtitle and the Clear button.
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.add(
                    Label::new(
                        RichText::new("PI Area Converter")
                            .size(21.0)
                            .family(semibold_family())
                            .color(pal.text),
                    )
                    .wrap_mode(TextWrapMode::Extend),
                );
                ui.add(
                    Label::new(
                        RichText::new("Ropani & Bigha land area converter")
                            .size(12.5)
                            .color(pal.muted),
                    )
                    .wrap_mode(TextWrapMode::Extend),
                );
            });

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ghost_button(ui, "Clear", pal).clicked() {
                    self.reset();
                }
            });
        });

        ui.add_space(SECTION_GAP);

        // Segmented control for the Ropani / Bigha systems.
        Frame::new()
            .fill(pal.segment_bg)
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::same(3))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let segment_width = ((ui.available_width() - 4.0) / 2.0).floor();
                ui.horizontal(|ui| {
                    for system in UnitSystem::ALL {
                        let selected = self.system == system;
                        if segment_button(ui, system.name(), selected, segment_width, pal).clicked()
                            && !selected
                        {
                            self.system = system;
                            self.reset();
                        }
                    }
                });
            });

        ui.add_space(SECTION_GAP);

        // Input section.
        ui.add(
            Label::new(
                RichText::new("Enter area")
                    .size(12.0)
                    .family(semibold_family())
                    .color(pal.muted),
            )
            .wrap_mode(TextWrapMode::Extend),
        );
        ui.add_space(6.0);

        let labels = self.system.input_labels();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = FIELD_GAP;
            let field_width = (ui.available_width() - FIELD_GAP * 3.0) / 4.0;
            for (index, label) in labels.into_iter().enumerate() {
                ui.allocate_ui_with_layout(
                    Vec2::new(field_width, INPUT_COLUMN_HEIGHT),
                    Layout::top_down(Align::Center),
                    |ui| {
                        ui.set_width(field_width);
                        ui.add(
                            Label::new(
                                RichText::new(label)
                                    .size(12.0)
                                    .family(semibold_family())
                                    .color(pal.muted),
                            )
                            .wrap_mode(TextWrapMode::Extend),
                        );
                        ui.add_space(4.0);
                        let edit = TextEdit::singleline(&mut self.inputs[index])
                            .id(input_id(index))
                            .desired_width(field_width)
                            .min_size(Vec2::new(field_width, FIELD_HEIGHT))
                            .font(FontId::proportional(17.0))
                            .text_color(pal.text)
                            .margin(Margin::symmetric(6, 10))
                            .align(Align2::CENTER_CENTER);
                        let response = ui.add(edit);
                        let sanitized = sanitize_numeric_input(&self.inputs[index]);
                        if sanitized != self.inputs[index] {
                            self.inputs[index] = sanitized;
                        }
                        if self.pending_focus == Some(index) {
                            response.request_focus();
                        }
                    },
                );
            }
        });
        self.pending_focus = None;

        ui.add_space(18.0);

        // Result cards: square metres, square feet and tsubo.
        let outputs = self.outputs();
        let card_width = (ui.available_width() - FIELD_GAP * 2.0) / 3.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = FIELD_GAP;
            for (unit, value) in outputs {
                result_card(ui, unit, &value, card_width, pal);
            }
        });

        ui.add_space(16.0);
        ui.vertical_centered(|ui| {
            ui.add(
                Label::new(RichText::new("from:PI").size(12.0).color(pal.muted))
                    .wrap_mode(TextWrapMode::Extend),
            );
        });
    }
}

impl eframe::App for AreaConverterApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.handle_keyboard(ui.ctx());
        let pal = Palette::for_dark(ui.visuals().dark_mode);
        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(pal.bg)
                    .inner_margin(Margin::symmetric(24, 20)),
            )
            .show(ui, |ui| {
                self.draw(ui, &pal);
            });
    }

    fn clear_color(&self, visuals: &egui::Visuals) -> [f32; 4] {
        Palette::for_dark(visuals.dark_mode)
            .bg
            .to_normalized_gamma_f32()
    }
}

/// Consumes Alt+`key` (Option+`key` on macOS) along with any text event it
/// produces, so the shortcut never types a character into a focused field.
fn consume_alt_shortcut(input: &mut egui::InputState, key: egui::Key) -> bool {
    let pressed = input.consume_key(egui::Modifiers::ALT, key);
    if pressed {
        input
            .events
            .retain(|event| !matches!(event, egui::Event::Text(_)));
    }
    pressed
}

/// A compact, rounded button with a subtle border (used for "Clear").
fn ghost_button(ui: &mut Ui, text: &str, pal: &Palette) -> Response {
    let button = Button::new(
        RichText::new(text)
            .size(13.0)
            .family(semibold_family())
            .color(pal.text),
    )
    .min_size(Vec2::new(64.0, 32.0))
    .corner_radius(CornerRadius::same(8));

    ui.scope(|ui| {
        let widgets = &mut ui.visuals_mut().widgets;
        configure_button_visuals(&mut widgets.inactive, pal.button_bg, pal.border);
        configure_button_visuals(&mut widgets.hovered, pal.button_hover, pal.border_strong);
        configure_button_visuals(&mut widgets.active, pal.segment_hover, pal.border_strong);
        configure_button_visuals(&mut widgets.open, pal.button_bg, pal.border);
        ui.add(button)
    })
    .inner
}

/// One half of the Ropani / Bigha segmented control.
fn segment_button(ui: &mut Ui, label: &str, selected: bool, width: f32, pal: &Palette) -> Response {
    let text_color = if selected { pal.on_accent } else { pal.text };
    let button = Button::new(
        RichText::new(label)
            .size(14.0)
            .family(semibold_family())
            .color(text_color),
    )
    .min_size(Vec2::new(width, 34.0))
    .corner_radius(CornerRadius::same(8));

    ui.scope(|ui| {
        let widgets = &mut ui.visuals_mut().widgets;
        let (inactive, hovered, active) = if selected {
            (pal.accent, pal.accent_hover, pal.accent_active)
        } else {
            (Color32::TRANSPARENT, pal.segment_hover, pal.segment_hover)
        };
        configure_button_visuals(&mut widgets.inactive, inactive, Color32::TRANSPARENT);
        configure_button_visuals(&mut widgets.hovered, hovered, Color32::TRANSPARENT);
        configure_button_visuals(&mut widgets.active, active, Color32::TRANSPARENT);
        configure_button_visuals(&mut widgets.open, inactive, Color32::TRANSPARENT);
        ui.add(button)
    })
    .inner
}

fn configure_button_visuals(
    visuals: &mut egui::style::WidgetVisuals,
    fill: Color32,
    border: Color32,
) {
    visuals.weak_bg_fill = fill;
    visuals.bg_fill = fill;
    visuals.bg_stroke = if border == Color32::TRANSPARENT {
        Stroke::NONE
    } else {
        Stroke::new(1.0, border)
    };
    visuals.corner_radius = CornerRadius::same(8);
    visuals.expansion = 0.0;
}

/// Draws one result card (unit label on top, value underneath).
fn result_card(ui: &mut Ui, unit: &str, value: &str, width: f32, pal: &Palette) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, CARD_HEIGHT), Sense::hover());
    let painter = ui.painter();
    painter.rect(
        rect,
        CornerRadius::same(12),
        pal.card,
        Stroke::new(1.0, pal.border),
        StrokeKind::Inside,
    );

    let value_size = match value.len() {
        0..=8 => 19.0,
        9..=11 => 16.5,
        12..=14 => 14.5,
        _ => 12.5,
    };
    let unit_galley = painter.layout_no_wrap(
        unit.to_owned(),
        FontId::new(12.0, semibold_family()),
        pal.muted,
    );
    let value_galley = painter.layout_no_wrap(
        value.to_owned(),
        FontId::new(value_size, semibold_family()),
        pal.text,
    );

    let gap = 6.0;
    let total_height = unit_galley.size().y + gap + value_galley.size().y;
    let top = rect.center().y - total_height / 2.0;

    let unit_pos = pos2(rect.center().x - unit_galley.size().x / 2.0, top);
    let value_pos = pos2(
        rect.center().x - value_galley.size().x / 2.0,
        top + unit_galley.size().y + gap,
    );
    painter.galley(unit_pos, unit_galley, pal.muted);
    painter.galley(value_pos, value_galley, pal.text);
}

fn configure_context(ctx: &egui::Context) {
    ctx.set_theme(ThemePreference::System);
    install_fonts(ctx);

    for theme in [Theme::Light, Theme::Dark] {
        let pal = Palette::for_dark(theme == Theme::Dark);
        let mut visuals = if theme == Theme::Dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };

        visuals.panel_fill = pal.bg;
        visuals.window_fill = pal.bg;
        visuals.extreme_bg_color = pal.input_bg;
        visuals.text_edit_bg_color = Some(pal.input_bg);
        visuals.weak_text_color = Some(pal.muted);
        visuals.selection.bg_fill = pal.selection;
        visuals.selection.stroke = Stroke::new(1.5, pal.accent);
        visuals.hyperlink_color = pal.accent;
        visuals.text_cursor.stroke = Stroke::new(2.0, pal.accent);

        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, pal.text);
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, pal.border);
        visuals.widgets.noninteractive.corner_radius = CornerRadius::same(10);

        visuals.widgets.inactive.bg_fill = pal.input_bg;
        visuals.widgets.inactive.weak_bg_fill = pal.button_bg;
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, pal.text);
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, pal.border);
        visuals.widgets.inactive.corner_radius = CornerRadius::same(10);

        visuals.widgets.hovered.bg_fill = pal.input_bg;
        visuals.widgets.hovered.weak_bg_fill = pal.button_hover;
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, pal.text);
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, pal.border_strong);
        visuals.widgets.hovered.corner_radius = CornerRadius::same(10);

        visuals.widgets.active.bg_fill = pal.input_bg;
        visuals.widgets.active.weak_bg_fill = pal.button_hover;
        visuals.widgets.active.fg_stroke = Stroke::new(1.0, pal.text);
        visuals.widgets.active.bg_stroke = Stroke::new(1.5, pal.accent);
        visuals.widgets.active.corner_radius = CornerRadius::same(10);

        visuals.widgets.open = visuals.widgets.hovered;

        ctx.set_visuals_of(theme, visuals);
        ctx.style_mut_of(theme, |style| {
            style.spacing.item_spacing = Vec2::new(8.0, 8.0);
            style.spacing.button_padding = Vec2::new(12.0, 6.0);
            style.spacing.interact_size = Vec2::new(0.0, 32.0);
        });
    }
}

/// Uses the platform's UI font (SF Pro on macOS, Segoe UI on Windows) when
/// available, with a weight-adjusted copy for semibold text.
fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let fallback = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();

    if let Some((regular, semibold)) = load_system_faces() {
        fonts
            .font_data
            .insert("app-regular".to_owned(), Arc::new(regular));
        fonts
            .font_data
            .insert("app-semibold".to_owned(), Arc::new(semibold));

        let mut proportional = vec!["app-regular".to_owned()];
        proportional.extend(fallback.iter().cloned());
        fonts
            .families
            .insert(FontFamily::Proportional, proportional);

        let mut semibold_chain = vec!["app-semibold".to_owned()];
        semibold_chain.extend(fallback.iter().cloned());
        fonts.families.insert(semibold_family(), semibold_chain);
    } else {
        fonts.families.insert(semibold_family(), fallback);
    }

    ctx.set_fonts(fonts);
}

fn variable_weight_tweak(weight: f32) -> FontTweak {
    FontTweak {
        coords: VariationCoords::new([("wght", weight)]),
        ..Default::default()
    }
}

#[cfg(target_os = "macos")]
fn load_system_faces() -> Option<(FontData, FontData)> {
    let bytes = std::fs::read("/System/Library/Fonts/SFNS.ttf").ok()?;
    let regular = FontData::from_owned(bytes.clone());
    let semibold = FontData::from_owned(bytes).tweak(variable_weight_tweak(600.0));
    Some((regular, semibold))
}

#[cfg(target_os = "windows")]
fn load_system_faces() -> Option<(FontData, FontData)> {
    // Windows 11 ships Segoe UI Variable. Windows 10 has static Segoe UI files.
    if let Ok(bytes) = std::fs::read("C:\\Windows\\Fonts\\SegUIVar.ttf") {
        let regular = FontData::from_owned(bytes.clone());
        let semibold = FontData::from_owned(bytes).tweak(variable_weight_tweak(600.0));
        return Some((regular, semibold));
    }

    let regular = FontData::from_owned(std::fs::read("C:\\Windows\\Fonts\\segoeui.ttf").ok()?);
    let semibold = std::fs::read("C:\\Windows\\Fonts\\seguisb.ttf")
        .or_else(|_| std::fs::read("C:\\Windows\\Fonts\\segoeuib.ttf"))
        .map(FontData::from_owned)
        .unwrap_or_else(|_| regular.clone());
    Some((regular, semibold))
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn load_system_faces() -> Option<(FontData, FontData)> {
    None
}
