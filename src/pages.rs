use egui::Ui;
use rust_constructor::{
    App, BackgroundType, BasicFrontResourceConfig, CustomRect, CustomRectConfig, Font,
    HorizontalAlign, ImageConfig, ImageTexture, PositionSizeConfig, SplitTime, Switch,
    SwitchAppearanceConfig, SwitchClickConfig, Text, TextConfig, Variable, VerticalAlign,
};

pub struct RcApp {
    pub inner: App,
}

#[derive(Debug)]
pub enum Translator {
    String(String),
    Number(u8),
}

impl RcApp {
    pub fn new(inner: App) -> Self {
        Self { inner }
    }

    pub fn translator(&self, target: Translator) -> Translator {
        match target {
            Translator::String(s) => Translator::Number(match s.as_str() {
                "０" => 0,
                "１" => 1,
                "２" => 2,
                "３" => 3,
                "４" => 4,
                "５" => 5,
                "６" => 6,
                "７" => 7,
                "８" => 8,
                "９" => 9,
                _ => 0,
            }),
            Translator::Number(n) => Translator::String(match n {
                0 => "０".to_string(),
                1 => "１".to_string(),
                2 => "２".to_string(),
                3 => "３".to_string(),
                4 => "４".to_string(),
                5 => "５".to_string(),
                6 => "６".to_string(),
                7 => "７".to_string(),
                8 => "８".to_string(),
                9 => "９".to_string(),
                _ => "０".to_string(),
            }),
        }
    }

    pub fn time_translator(&self, target_list: [String; 3]) -> [u8; 3] {
        let [
            h_tens_digit,
            h_units_digit,
            m_tens_digit,
            m_units_digit,
            s_tens_digit,
            s_units_digit,
        ] = [
            self.translator(Translator::String(target_list[0][0..3].to_string())),
            self.translator(Translator::String(target_list[0][3..6].to_string())),
            self.translator(Translator::String(target_list[1][0..3].to_string())),
            self.translator(Translator::String(target_list[1][3..6].to_string())),
            self.translator(Translator::String(target_list[2][0..3].to_string())),
            self.translator(Translator::String(target_list[2][3..6].to_string())),
        ];
        if let [
            Translator::Number(h_tens_digit),
            Translator::Number(h_units_digit),
            Translator::Number(m_tens_digit),
            Translator::Number(m_units_digit),
            Translator::Number(s_tens_digit),
            Translator::Number(s_units_digit),
        ] = [
            h_tens_digit,
            h_units_digit,
            m_tens_digit,
            m_units_digit,
            s_tens_digit,
            s_units_digit,
        ] {
            [
                h_tens_digit * 10 + h_units_digit,
                m_tens_digit * 10 + m_units_digit,
                s_tens_digit * 10 + s_units_digit,
            ]
        } else {
            panic!("???")
        }
    }

    pub fn string_translator(&self, target_list: [u8; 3]) -> [String; 3] {
        let [
            h_tens_digit,
            h_units_digit,
            m_tens_digit,
            m_units_digit,
            s_tens_digit,
            s_units_digit,
        ] = [
            self.translator(Translator::Number(target_list[0] / 10)),
            self.translator(Translator::Number(target_list[0] % 10)),
            self.translator(Translator::Number(target_list[1] / 10)),
            self.translator(Translator::Number(target_list[1] % 10)),
            self.translator(Translator::Number(target_list[2] / 10)),
            self.translator(Translator::Number(target_list[2] % 10)),
        ];
        if let [
            Translator::String(h_tens_digit),
            Translator::String(h_units_digit),
            Translator::String(m_tens_digit),
            Translator::String(m_units_digit),
            Translator::String(s_tens_digit),
            Translator::String(s_units_digit),
        ] = [
            h_tens_digit,
            h_units_digit,
            m_tens_digit,
            m_units_digit,
            s_tens_digit,
            s_units_digit,
        ] {
            [
                h_tens_digit + &h_units_digit,
                m_tens_digit + &m_units_digit,
                s_tens_digit + &s_units_digit,
            ]
        } else {
            panic!("???")
        }
    }

    pub fn num_handler(
        &mut self,
        tens_digit_max: u8,
        is_h: bool,
        origin_num: String,
        ui: &mut Ui,
    ) -> String {
        let mut return_num = origin_num.clone();
        if let Some(num) = (0..=9).find(|&i| {
            let key = match i {
                0 => egui::Key::Num0,
                1 => egui::Key::Num1,
                2 => egui::Key::Num2,
                3 => egui::Key::Num3,
                4 => egui::Key::Num4,
                5 => egui::Key::Num5,
                6 => egui::Key::Num6,
                7 => egui::Key::Num7,
                8 => egui::Key::Num8,
                9 => egui::Key::Num9,
                _ => unreachable!(),
            };
            ui.input(|x| x.key_pressed(key))
        }) {
            let translated_num = self.translator(Translator::Number(num));
            let units_digit = self.translator(Translator::String(origin_num[3..6].to_string()));
            let tens_digit = self.translator(Translator::String(origin_num[0..3].to_string()));
            if let (
                Translator::String(translated_num),
                Translator::Number(units_digit),
                Translator::Number(tens_digit),
            ) = (translated_num, units_digit, tens_digit)
                && self.inner.tick_interval
                    <= self.inner.timer.now_time
                        - self.inner.get_split_time("InputInterval").unwrap()[1]
            {
                if !(self.inner.timer.now_time
                    - self.inner.get_split_time("InputInterval").unwrap()[1]
                    > 0.3
                    || units_digit > tens_digit_max
                    || is_h && num > 3 && units_digit == 2)
                {
                    return_num = origin_num[3..6].to_string() + &translated_num;
                } else if !(is_h && num > 3 && tens_digit == 2) {
                    return_num = origin_num[0..3].to_string() + &translated_num;
                };
                self.inner.reset_split_time("InputInterval").unwrap();
            };
        };
        return_num
    }
}

impl eframe::App for RcApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self
            .inner
            .check_resource_exists("Launch", "rust_constructor::PageData")
            .is_none()
        {
            self.inner
                .add_resource(
                    "Launch",
                    rust_constructor::PageData::default().forced_update(true),
                )
                .unwrap();
        };
        match &*self.inner.current_page.clone() {
            "Launch" => {
                if !self
                    .inner
                    .check_updated(&self.inner.current_page.clone())
                    .unwrap()
                {
                    self.inner
                        .add_resource(
                            "HInput",
                            Variable::default().value(Some("００".to_string())),
                        )
                        .unwrap();
                    self.inner
                        .add_resource(
                            "MInput",
                            Variable::default().value(Some("２５".to_string())),
                        )
                        .unwrap();
                    self.inner
                        .add_resource(
                            "SInput",
                            Variable::default().value(Some("００".to_string())),
                        )
                        .unwrap();
                    self.inner
                        .add_resource(
                            "RemainingTime",
                            Variable::default().value(Some([0_u8, 0, 0])),
                        )
                        .unwrap();
                    self.inner
                        .add_resource("FocusTime", Variable::default().value(Some([0_u8, 25, 0])))
                        .unwrap();
                    self.inner
                        .add_resource("BreakTime", Variable::default().value(Some([0_u8, 5, 0])))
                        .unwrap();
                    self.inner
                        .add_resource("State", Variable::default().value(Some(0_u8)))
                        .unwrap();
                    self.inner
                        .add_resource(
                            "Start",
                            ImageTexture::default()
                                .ctx(ctx)
                                .cite_path("assets/images/light_start.png"),
                        )
                        .unwrap();
                    self.inner
                        .add_resource(
                            "Pause",
                            ImageTexture::default()
                                .ctx(ctx)
                                .cite_path("assets/images/light_pause.png"),
                        )
                        .unwrap();
                    self.inner
                        .add_resource(
                            "Confirm",
                            ImageTexture::default()
                                .ctx(ctx)
                                .cite_path("assets/images/light_confirm.png"),
                        )
                        .unwrap();
                    self.inner
                        .add_resource(
                            "Cancel",
                            ImageTexture::default()
                                .ctx(ctx)
                                .cite_path("assets/images/light_cancel.png"),
                        )
                        .unwrap();
                    self.inner
                        .add_resource(
                            "Add",
                            ImageTexture::default()
                                .ctx(ctx)
                                .cite_path("assets/images/light_add.png"),
                        )
                        .unwrap();
                    self.inner
                        .add_resource(
                            "Stop",
                            ImageTexture::default()
                                .ctx(ctx)
                                .cite_path("assets/images/light_stop.png"),
                        )
                        .unwrap();
                    self.inner
                        .add_resource("InputInterval", SplitTime::default())
                        .unwrap();
                    self.inner
                        .add_resource("PauseCorrection", Variable::default().value(Some(0_f32)))
                        .unwrap();
                    self.inner
                        .add_resource("Text", Font::default().path("assets/fonts/text.ttf"))
                        .unwrap();
                    self.inner.register_all_fonts(ctx);
                    self.inner
                        .add_resource(
                            "Timer",
                            Text::default()
                                .basic_front_resource_config(
                                    &BasicFrontResourceConfig::default().position_size_config(
                                        PositionSizeConfig::default()
                                            .x_size_grid(1_f32, 1_f32)
                                            .y_size_grid(1_f32, 1_f32)
                                            .origin_size(0_f32, 0_f32)
                                            .origin_position(0_f32, -30_f32)
                                            .display_method(
                                                rust_constructor::HorizontalAlign::Center,
                                                rust_constructor::VerticalAlign::Bottom,
                                            )
                                            .x_location_grid(1_f32, 2_f32)
                                            .y_location_grid(1_f32, 2_f32),
                                    ),
                                )
                                .color(227, 227, 227)
                                .ignore_render_layer(true)
                                .selectable(false)
                                .auto_fit(true, true)
                                .font_size(100_f32),
                        )
                        .unwrap();
                    self.inner
                        .add_resource("StartTime", SplitTime::default())
                        .unwrap();
                };
                self.inner
                    .check_enter_updated(&self.inner.current_page.clone())
                    .unwrap();
                egui::CentralPanel::default().show(ctx, |ui| {
                    let mut state = self.inner.get_variable::<u8>("State").unwrap().unwrap();
                    self.inner
                        .use_resource("Launch", "rust_constructor::PageData", ui, ctx)
                        .unwrap();
                    ctx.set_visuals(egui::Visuals::light());
                    self.inner
                        .quick_place(
                            "Timer",
                            CustomRect::default()
                                .basic_front_resource_config(
                                    &BasicFrontResourceConfig::default().position_size_config(
                                        PositionSizeConfig::default()
                                            .origin_size(648_f32, 132_f32)
                                            .origin_position(0_f32, -30_f32)
                                            .display_method(
                                                rust_constructor::HorizontalAlign::Center,
                                                rust_constructor::VerticalAlign::Bottom,
                                            )
                                            .x_location_grid(1_f32, 2_f32)
                                            .y_location_grid(1_f32, 2_f32),
                                    ),
                                )
                                .color(176, 176, 176)
                                .rounding(10_f32)
                                .border_width(0_f32),
                            ui,
                            ctx,
                        )
                        .unwrap();
                    self.inner
                        .quick_place(
                            "Hint",
                            Text::default()
                                .basic_front_resource_config(
                                    &BasicFrontResourceConfig::default().position_size_config(
                                        PositionSizeConfig::default()
                                            .x_size_grid(1_f32, 1_f32)
                                            .y_size_grid(1_f32, 1_f32)
                                            .origin_size(0_f32, 0_f32)
                                            .origin_position(0_f32, 20_f32)
                                            .display_method(
                                                rust_constructor::HorizontalAlign::Center,
                                                rust_constructor::VerticalAlign::Bottom,
                                            )
                                            .x_location_grid(1_f32, 2_f32)
                                            .y_location_grid(1_f32, 2_f32),
                                    ),
                                )
                                .color(227, 227, 227)
                                .ignore_render_layer(true)
                                .background_color(176, 176, 176)
                                .background_alpha(255)
                                .background_rounding(10_f32)
                                .selectable(false)
                                .auto_fit(true, true)
                                .font_size(32_f32),
                            ui,
                            ctx,
                        )
                        .unwrap();
                    match state {
                        0 | 1 => {
                            self.inner
                                .quick_place(
                                    "HInput",
                                    Switch::default()
                                        .click_method(vec![SwitchClickConfig {
                                            click_method: egui::PointerButton::Primary,
                                            action: true,
                                        }])
                                        .state_amount(2)
                                        .background_type(&BackgroundType::CustomRect(
                                            CustomRectConfig::default()
                                                .border_width(Some(0_f32))
                                                .rounding(Some(10_f32))
                                                .position_size_config(Some(
                                                    PositionSizeConfig::default()
                                                        .origin_size(180_f32, 110_f32)
                                                        .origin_position(-224_f32, -40_f32)
                                                        .x_location_grid(1_f32, 2_f32)
                                                        .y_location_grid(1_f32, 2_f32)
                                                        .display_method(
                                                            HorizontalAlign::Center,
                                                            VerticalAlign::Bottom,
                                                        ),
                                                )),
                                        ))
                                        .text_config(
                                            &TextConfig::default().content(Some("".to_string())),
                                        )
                                        .hint_text_config(
                                            &TextConfig::default().content(Some("".to_string())),
                                        )
                                        .enable_animation(false, false)
                                        .appearance(&[
                                            SwitchAppearanceConfig {
                                                background_config: BackgroundType::CustomRect(
                                                    CustomRectConfig::default().alpha(Some(0)),
                                                ),
                                                ..Default::default()
                                            },
                                            SwitchAppearanceConfig {
                                                background_config: BackgroundType::CustomRect(
                                                    CustomRectConfig::default()
                                                        .alpha(Some(255))
                                                        .color(Some([227, 174, 41])),
                                                ),
                                                ..Default::default()
                                            },
                                        ]),
                                    ui,
                                    ctx,
                                )
                                .unwrap();
                            self.inner
                                .quick_place(
                                    "MInput",
                                    Switch::default()
                                        .click_method(vec![SwitchClickConfig {
                                            click_method: egui::PointerButton::Primary,
                                            action: true,
                                        }])
                                        .state_amount(2)
                                        .background_type(&BackgroundType::CustomRect(
                                            CustomRectConfig::default()
                                                .border_width(Some(0_f32))
                                                .rounding(Some(10_f32))
                                                .position_size_config(Some(
                                                    PositionSizeConfig::default()
                                                        .origin_size(180_f32, 110_f32)
                                                        .origin_position(0_f32, -40_f32)
                                                        .x_location_grid(1_f32, 2_f32)
                                                        .y_location_grid(1_f32, 2_f32)
                                                        .display_method(
                                                            HorizontalAlign::Center,
                                                            VerticalAlign::Bottom,
                                                        ),
                                                )),
                                        ))
                                        .text_config(
                                            &TextConfig::default().content(Some("".to_string())),
                                        )
                                        .hint_text_config(
                                            &TextConfig::default().content(Some("".to_string())),
                                        )
                                        .enable_animation(false, false)
                                        .appearance(&[
                                            SwitchAppearanceConfig {
                                                background_config: BackgroundType::CustomRect(
                                                    CustomRectConfig::default().alpha(Some(0)),
                                                ),
                                                ..Default::default()
                                            },
                                            SwitchAppearanceConfig {
                                                background_config: BackgroundType::CustomRect(
                                                    CustomRectConfig::default()
                                                        .alpha(Some(255))
                                                        .color(Some([227, 174, 41])),
                                                ),
                                                ..Default::default()
                                            },
                                        ]),
                                    ui,
                                    ctx,
                                )
                                .unwrap();
                            self.inner
                                .quick_place(
                                    "SInput",
                                    Switch::default()
                                        .click_method(vec![SwitchClickConfig {
                                            click_method: egui::PointerButton::Primary,
                                            action: true,
                                        }])
                                        .state_amount(2)
                                        .background_type(&BackgroundType::CustomRect(
                                            CustomRectConfig::default()
                                                .border_width(Some(0_f32))
                                                .rounding(Some(10_f32))
                                                .position_size_config(Some(
                                                    PositionSizeConfig::default()
                                                        .origin_size(180_f32, 110_f32)
                                                        .origin_position(224_f32, -40_f32)
                                                        .x_location_grid(1_f32, 2_f32)
                                                        .y_location_grid(1_f32, 2_f32)
                                                        .display_method(
                                                            HorizontalAlign::Center,
                                                            VerticalAlign::Bottom,
                                                        ),
                                                )),
                                        ))
                                        .text_config(
                                            &TextConfig::default().content(Some("".to_string())),
                                        )
                                        .hint_text_config(
                                            &TextConfig::default().content(Some("".to_string())),
                                        )
                                        .enable_animation(false, false)
                                        .appearance(&[
                                            SwitchAppearanceConfig {
                                                background_config: BackgroundType::CustomRect(
                                                    CustomRectConfig::default().alpha(Some(0)),
                                                ),
                                                ..Default::default()
                                            },
                                            SwitchAppearanceConfig {
                                                background_config: BackgroundType::CustomRect(
                                                    CustomRectConfig::default()
                                                        .alpha(Some(255))
                                                        .color(Some([227, 174, 41])),
                                                ),
                                                ..Default::default()
                                            },
                                        ]),
                                    ui,
                                    ctx,
                                )
                                .unwrap();
                            self.inner
                                .quick_place(
                                    "Confirm",
                                    Switch::default()
                                        .click_method(vec![SwitchClickConfig {
                                            click_method: egui::PointerButton::Primary,
                                            action: true,
                                        }])
                                        .state_amount(1)
                                        .background_type(&BackgroundType::Image(
                                            ImageConfig::default()
                                                .cite_texture(Some("Confirm".to_string()))
                                                .position_size_config(Some(
                                                    PositionSizeConfig::default()
                                                        .origin_size(70_f32, 70_f32)
                                                        .origin_position(110_f32, 30_f32)
                                                        .x_location_grid(1_f32, 2_f32)
                                                        .y_location_grid(1_f32, 2_f32)
                                                        .display_method(
                                                            HorizontalAlign::Center,
                                                            VerticalAlign::Top,
                                                        ),
                                                )),
                                        ))
                                        .text_config(
                                            &TextConfig::default()
                                                .content(Some("".to_string()))
                                                .selectable(Some(false))
                                                .position_size_config(Some(
                                                    PositionSizeConfig::default()
                                                        .origin_size(200_f32, 100_f32),
                                                )),
                                        )
                                        .hint_text_config(
                                            &TextConfig::default()
                                                .content(Some(" 确认 ".to_string()))
                                                .background_rounding(Some(2_f32))
                                                .position_size_config(Some(
                                                    PositionSizeConfig::default()
                                                        .origin_size(200_f32, 50_f32)
                                                        .offset(5_f32, 5_f32),
                                                )),
                                        )
                                        .enable_animation(false, true)
                                        .appearance(&[
                                            SwitchAppearanceConfig {
                                                background_config: BackgroundType::Image(
                                                    ImageConfig::default()
                                                        .overlay_color(Some([255, 255, 255])),
                                                ),
                                                ..Default::default()
                                            },
                                            SwitchAppearanceConfig {
                                                background_config: BackgroundType::Image(
                                                    ImageConfig::default()
                                                        .overlay_color(Some([100, 100, 100])),
                                                ),
                                                ..Default::default()
                                            },
                                        ]),
                                    ui,
                                    ctx,
                                )
                                .unwrap();
                            self.inner
                                .quick_place(
                                    "Cancel",
                                    Switch::default()
                                        .click_method(vec![SwitchClickConfig {
                                            click_method: egui::PointerButton::Primary,
                                            action: true,
                                        }])
                                        .state_amount(1)
                                        .background_type(&BackgroundType::Image(
                                            ImageConfig::default()
                                                .cite_texture(Some("Cancel".to_string()))
                                                .position_size_config(Some(
                                                    PositionSizeConfig::default()
                                                        .origin_size(70_f32, 70_f32)
                                                        .origin_position(-110_f32, 30_f32)
                                                        .x_location_grid(1_f32, 2_f32)
                                                        .y_location_grid(1_f32, 2_f32)
                                                        .display_method(
                                                            HorizontalAlign::Center,
                                                            VerticalAlign::Top,
                                                        ),
                                                )),
                                        ))
                                        .text_config(
                                            &TextConfig::default()
                                                .content(Some("".to_string()))
                                                .selectable(Some(false))
                                                .position_size_config(Some(
                                                    PositionSizeConfig::default()
                                                        .origin_size(200_f32, 100_f32),
                                                )),
                                        )
                                        .hint_text_config(
                                            &TextConfig::default()
                                                .content(Some(" 取消 ".to_string()))
                                                .background_rounding(Some(2_f32))
                                                .position_size_config(Some(
                                                    PositionSizeConfig::default()
                                                        .origin_size(200_f32, 50_f32)
                                                        .offset(5_f32, 5_f32),
                                                )),
                                        )
                                        .enable_animation(false, true)
                                        .appearance(&[
                                            SwitchAppearanceConfig {
                                                background_config: BackgroundType::Image(
                                                    ImageConfig::default()
                                                        .overlay_color(Some([255, 255, 255])),
                                                ),
                                                ..Default::default()
                                            },
                                            SwitchAppearanceConfig {
                                                background_config: BackgroundType::Image(
                                                    ImageConfig::default()
                                                        .overlay_color(Some([100, 100, 100])),
                                                ),
                                                ..Default::default()
                                            },
                                        ]),
                                    ui,
                                    ctx,
                                )
                                .unwrap();
                            let confirm = self.inner.check_switch_data("Confirm").unwrap();
                            let cancel = self.inner.check_switch_data("Cancel").unwrap();
                            if confirm.switched {
                                let time = self.time_translator([
                                    self.inner
                                        .get_variable::<String>("HInput")
                                        .unwrap()
                                        .unwrap(),
                                    self.inner
                                        .get_variable::<String>("MInput")
                                        .unwrap()
                                        .unwrap(),
                                    self.inner
                                        .get_variable::<String>("SInput")
                                        .unwrap()
                                        .unwrap(),
                                ]);
                                if state == 0 {
                                    let break_time = self.string_translator(
                                        self.inner
                                            .get_variable::<[u8; 3]>("BreakTime")
                                            .unwrap()
                                            .unwrap(),
                                    );
                                    self.inner
                                        .modify_variable("HInput", Some(break_time[0].clone()))
                                        .unwrap();
                                    self.inner
                                        .modify_variable("MInput", Some(break_time[1].clone()))
                                        .unwrap();
                                    self.inner
                                        .modify_variable("SInput", Some(break_time[2].clone()))
                                        .unwrap();
                                    self.inner.modify_variable("FocusTime", Some(time)).unwrap();
                                } else {
                                    let focus_time = self.string_translator(
                                        self.inner
                                            .get_variable::<[u8; 3]>("FocusTime")
                                            .unwrap()
                                            .unwrap(),
                                    );
                                    self.inner
                                        .modify_variable("HInput", Some(focus_time[0].clone()))
                                        .unwrap();
                                    self.inner
                                        .modify_variable("MInput", Some(focus_time[1].clone()))
                                        .unwrap();
                                    self.inner
                                        .modify_variable("SInput", Some(focus_time[2].clone()))
                                        .unwrap();
                                    self.inner.modify_variable("BreakTime", Some(time)).unwrap();
                                };
                                state += 1;
                            };
                            if cancel.switched {
                                let focus_time = self.string_translator(
                                    self.inner
                                        .get_variable::<[u8; 3]>("FocusTime")
                                        .unwrap()
                                        .unwrap(),
                                );
                                self.inner
                                    .modify_variable("HInput", Some(focus_time[0].clone()))
                                    .unwrap();
                                self.inner
                                    .modify_variable("MInput", Some(focus_time[1].clone()))
                                    .unwrap();
                                self.inner
                                    .modify_variable("SInput", Some(focus_time[2].clone()))
                                    .unwrap();
                                state -= 1;
                            };
                            let h_input = self.inner.check_switch_data("HInput").unwrap();
                            let m_input = self.inner.check_switch_data("MInput").unwrap();
                            let s_input = self.inner.check_switch_data("SInput").unwrap();
                            if h_input.state == 1 {
                                if h_input.switched {
                                    let m_input = self
                                        .inner
                                        .get_resource_mut::<Switch>(
                                            "MInput",
                                            "rust_constructor::Switch",
                                        )
                                        .unwrap();
                                    m_input.state = 0;
                                    let s_input = self
                                        .inner
                                        .get_resource_mut::<Switch>(
                                            "SInput",
                                            "rust_constructor::Switch",
                                        )
                                        .unwrap();
                                    s_input.state = 0;
                                };
                                let num = self
                                    .inner
                                    .get_variable::<String>("HInput")
                                    .unwrap()
                                    .unwrap();
                                let result = self.num_handler(2, true, num, ui);
                                self.inner.modify_variable("HInput", Some(result)).unwrap();
                            };
                            if m_input.state == 1 {
                                if m_input.switched {
                                    let h_input = self
                                        .inner
                                        .get_resource_mut::<Switch>(
                                            "HInput",
                                            "rust_constructor::Switch",
                                        )
                                        .unwrap();
                                    h_input.state = 0;
                                    let s_input = self
                                        .inner
                                        .get_resource_mut::<Switch>(
                                            "SInput",
                                            "rust_constructor::Switch",
                                        )
                                        .unwrap();
                                    s_input.state = 0;
                                };
                                let num = self
                                    .inner
                                    .get_variable::<String>("MInput")
                                    .unwrap()
                                    .unwrap();
                                let result = self.num_handler(5, false, num, ui);
                                self.inner.modify_variable("MInput", Some(result)).unwrap();
                            };
                            if s_input.state == 1 {
                                if s_input.switched {
                                    let h_input = self
                                        .inner
                                        .get_resource_mut::<Switch>(
                                            "HInput",
                                            "rust_constructor::Switch",
                                        )
                                        .unwrap();
                                    h_input.state = 0;
                                    let m_input = self
                                        .inner
                                        .get_resource_mut::<Switch>(
                                            "MInput",
                                            "rust_constructor::Switch",
                                        )
                                        .unwrap();
                                    m_input.state = 0;
                                };
                                let num = self
                                    .inner
                                    .get_variable::<String>("SInput")
                                    .unwrap()
                                    .unwrap();
                                let result = self.num_handler(5, false, num, ui);
                                self.inner.modify_variable("SInput", Some(result)).unwrap();
                            };
                            let h_num = self
                                .inner
                                .get_variable::<String>("HInput")
                                .unwrap()
                                .unwrap();
                            let m_num = self
                                .inner
                                .get_variable::<String>("MInput")
                                .unwrap()
                                .unwrap();
                            let s_num = self
                                .inner
                                .get_variable::<String>("SInput")
                                .unwrap()
                                .unwrap();
                            let text = self
                                .inner
                                .get_resource_mut::<Text>("Timer", "rust_constructor::Text")
                                .unwrap();
                            text.content = format!("{h_num}:{m_num}:{s_num}");
                            let confirm = self
                                .inner
                                .get_resource_mut::<Switch>("Confirm", "rust_constructor::Switch")
                                .unwrap();
                            confirm.enable =
                                !(h_num == "００" && m_num == "００" && s_num == "００");
                            let cancel = self
                                .inner
                                .get_resource_mut::<Switch>("Cancel", "rust_constructor::Switch")
                                .unwrap();
                            cancel.enable = state != 0;
                        }
                        2 => {
                            self.inner
                                .quick_place(
                                    "Start",
                                    Switch::default()
                                        .click_method(vec![SwitchClickConfig {
                                            click_method: egui::PointerButton::Primary,
                                            action: true,
                                        }])
                                        .state_amount(2)
                                        .background_type(&BackgroundType::Image(
                                            ImageConfig::default()
                                                .cite_texture(Some("Start".to_string()))
                                                .position_size_config(Some(
                                                    PositionSizeConfig::default()
                                                        .origin_size(70_f32, 70_f32)
                                                        .origin_position(-110_f32, 30_f32)
                                                        .x_location_grid(1_f32, 2_f32)
                                                        .y_location_grid(1_f32, 2_f32)
                                                        .display_method(
                                                            HorizontalAlign::Center,
                                                            VerticalAlign::Top,
                                                        ),
                                                )),
                                        ))
                                        .text_config(
                                            &TextConfig::default()
                                                .content(Some("".to_string()))
                                                .selectable(Some(false))
                                                .position_size_config(Some(
                                                    PositionSizeConfig::default()
                                                        .origin_size(200_f32, 100_f32),
                                                )),
                                        )
                                        .hint_text_config(
                                            &TextConfig::default()
                                                .background_rounding(Some(2_f32))
                                                .position_size_config(Some(
                                                    PositionSizeConfig::default()
                                                        .origin_size(200_f32, 50_f32)
                                                        .offset(5_f32, 5_f32),
                                                )),
                                        )
                                        .enable_animation(false, true)
                                        .appearance(&[
                                            SwitchAppearanceConfig {
                                                background_config: BackgroundType::Image(
                                                    ImageConfig::default()
                                                        .cite_texture(Some("Start".to_string()))
                                                        .overlay_color(Some([255, 255, 255])),
                                                ),
                                                text_config: TextConfig::default(),
                                                hint_text_config: TextConfig::default()
                                                    .content(Some(" 开始计时 ".to_string())),
                                            },
                                            SwitchAppearanceConfig {
                                                background_config: BackgroundType::Image(
                                                    ImageConfig::default()
                                                        .cite_texture(Some("Start".to_string()))
                                                        .overlay_color(Some([100, 100, 100])),
                                                ),
                                                text_config: TextConfig::default(),
                                                hint_text_config: TextConfig::default()
                                                    .content(Some(" 开始计时 ".to_string())),
                                            },
                                            SwitchAppearanceConfig {
                                                background_config: BackgroundType::Image(
                                                    ImageConfig::default()
                                                        .cite_texture(Some("Pause".to_string()))
                                                        .overlay_color(Some([255, 255, 255])),
                                                ),
                                                text_config: TextConfig::default(),
                                                hint_text_config: TextConfig::default()
                                                    .content(Some(" 停止计时 ".to_string())),
                                            },
                                            SwitchAppearanceConfig {
                                                background_config: BackgroundType::Image(
                                                    ImageConfig::default()
                                                        .cite_texture(Some("Pause".to_string()))
                                                        .overlay_color(Some([100, 100, 100])),
                                                ),
                                                text_config: TextConfig::default(),
                                                hint_text_config: TextConfig::default()
                                                    .content(Some(" 停止计时 ".to_string())),
                                            },
                                        ]),
                                    ui,
                                    ctx,
                                )
                                .unwrap();
                            self.inner
                                .quick_place(
                                    "Add",
                                    Switch::default()
                                        .click_method(vec![SwitchClickConfig {
                                            click_method: egui::PointerButton::Primary,
                                            action: true,
                                        }])
                                        .state_amount(1)
                                        .background_type(&BackgroundType::Image(
                                            ImageConfig::default()
                                                .cite_texture(Some("Add".to_string()))
                                                .position_size_config(Some(
                                                    PositionSizeConfig::default()
                                                        .origin_size(70_f32, 70_f32)
                                                        .origin_position(110_f32, 30_f32)
                                                        .x_location_grid(1_f32, 2_f32)
                                                        .y_location_grid(1_f32, 2_f32)
                                                        .display_method(
                                                            HorizontalAlign::Center,
                                                            VerticalAlign::Top,
                                                        ),
                                                )),
                                        ))
                                        .text_config(
                                            &TextConfig::default()
                                                .content(Some("".to_string()))
                                                .selectable(Some(false))
                                                .position_size_config(Some(
                                                    PositionSizeConfig::default()
                                                        .origin_size(200_f32, 100_f32),
                                                )),
                                        )
                                        .hint_text_config(
                                            &TextConfig::default()
                                                .background_rounding(Some(2_f32))
                                                .content(Some(" 重设时间 ".to_string()))
                                                .position_size_config(Some(
                                                    PositionSizeConfig::default()
                                                        .origin_size(200_f32, 50_f32)
                                                        .offset(5_f32, 5_f32),
                                                )),
                                        )
                                        .enable_animation(false, true)
                                        .appearance(&[
                                            SwitchAppearanceConfig {
                                                background_config: BackgroundType::Image(
                                                    ImageConfig::default()
                                                        .overlay_color(Some([255, 255, 255])),
                                                ),
                                                ..Default::default()
                                            },
                                            SwitchAppearanceConfig {
                                                background_config: BackgroundType::Image(
                                                    ImageConfig::default()
                                                        .overlay_color(Some([100, 100, 100])),
                                                ),
                                                ..Default::default()
                                            },
                                        ]),
                                    ui,
                                    ctx,
                                )
                                .unwrap();
                            let add = self.inner.check_switch_data("Add").unwrap();
                            if add.switched {
                                state = 0;
                                let focus_time = self.string_translator(
                                    self.inner
                                        .get_variable::<[u8; 3]>("FocusTime")
                                        .unwrap()
                                        .unwrap(),
                                );
                                self.inner
                                    .modify_variable("HInput", Some(focus_time[0].clone()))
                                    .unwrap();
                                self.inner
                                    .modify_variable("MInput", Some(focus_time[1].clone()))
                                    .unwrap();
                                self.inner
                                    .modify_variable("SInput", Some(focus_time[2].clone()))
                                    .unwrap();
                            };
                            let start = self.inner.check_switch_data("Start").unwrap();
                            if start.switched && start.state == 1 {
                                state += 1;
                                self.inner.reset_split_time("StartTime").unwrap();
                                self.inner
                                    .modify_variable(
                                        "RemainingTime",
                                        Some(
                                            self.inner
                                                .get_variable::<[u8; 3]>("FocusTime")
                                                .unwrap()
                                                .unwrap(),
                                        ),
                                    )
                                    .unwrap();
                            };
                        }
                        3 | 4 => {
                            self.inner
                                .quick_place(
                                    "Stop",
                                    Switch::default()
                                        .click_method(vec![SwitchClickConfig {
                                            click_method: egui::PointerButton::Primary,
                                            action: true,
                                        }])
                                        .state_amount(1)
                                        .background_type(&BackgroundType::Image(
                                            ImageConfig::default()
                                                .cite_texture(Some("Stop".to_string()))
                                                .position_size_config(Some(
                                                    PositionSizeConfig::default()
                                                        .origin_size(70_f32, 70_f32)
                                                        .origin_position(110_f32, 30_f32)
                                                        .x_location_grid(1_f32, 2_f32)
                                                        .y_location_grid(1_f32, 2_f32)
                                                        .display_method(
                                                            HorizontalAlign::Center,
                                                            VerticalAlign::Top,
                                                        ),
                                                )),
                                        ))
                                        .text_config(
                                            &TextConfig::default()
                                                .content(Some("".to_string()))
                                                .selectable(Some(false))
                                                .position_size_config(Some(
                                                    PositionSizeConfig::default()
                                                        .origin_size(200_f32, 100_f32),
                                                )),
                                        )
                                        .hint_text_config(
                                            &TextConfig::default()
                                                .content(Some(" 停止计时 ".to_string()))
                                                .background_rounding(Some(2_f32))
                                                .position_size_config(Some(
                                                    PositionSizeConfig::default()
                                                        .origin_size(200_f32, 50_f32)
                                                        .offset(5_f32, 5_f32),
                                                )),
                                        )
                                        .enable_animation(false, true)
                                        .appearance(&[
                                            SwitchAppearanceConfig {
                                                background_config: BackgroundType::Image(
                                                    ImageConfig::default()
                                                        .overlay_color(Some([255, 255, 255])),
                                                ),
                                                ..Default::default()
                                            },
                                            SwitchAppearanceConfig {
                                                background_config: BackgroundType::Image(
                                                    ImageConfig::default()
                                                        .overlay_color(Some([100, 100, 100])),
                                                ),
                                                ..Default::default()
                                            },
                                        ]),
                                    ui,
                                    ctx,
                                )
                                .unwrap();
                            self.inner
                                .quick_place(
                                    "Start",
                                    Switch::default()
                                        .click_method(vec![SwitchClickConfig {
                                            click_method: egui::PointerButton::Primary,
                                            action: true,
                                        }])
                                        .state_amount(2)
                                        .background_type(&BackgroundType::Image(
                                            ImageConfig::default()
                                                .cite_texture(Some("Start".to_string()))
                                                .position_size_config(Some(
                                                    PositionSizeConfig::default()
                                                        .origin_size(70_f32, 70_f32)
                                                        .origin_position(-110_f32, 30_f32)
                                                        .x_location_grid(1_f32, 2_f32)
                                                        .y_location_grid(1_f32, 2_f32)
                                                        .display_method(
                                                            HorizontalAlign::Center,
                                                            VerticalAlign::Top,
                                                        ),
                                                )),
                                        ))
                                        .text_config(
                                            &TextConfig::default()
                                                .content(Some("".to_string()))
                                                .selectable(Some(false))
                                                .position_size_config(Some(
                                                    PositionSizeConfig::default()
                                                        .origin_size(200_f32, 100_f32),
                                                )),
                                        )
                                        .hint_text_config(
                                            &TextConfig::default()
                                                .background_rounding(Some(2_f32))
                                                .position_size_config(Some(
                                                    PositionSizeConfig::default()
                                                        .origin_size(200_f32, 50_f32)
                                                        .offset(5_f32, 5_f32),
                                                )),
                                        )
                                        .enable_animation(false, true)
                                        .appearance(&[
                                            SwitchAppearanceConfig {
                                                background_config: BackgroundType::Image(
                                                    ImageConfig::default()
                                                        .cite_texture(Some("Start".to_string()))
                                                        .overlay_color(Some([255, 255, 255])),
                                                ),
                                                text_config: TextConfig::default(),
                                                hint_text_config: TextConfig::default()
                                                    .content(Some(" 开始计时 ".to_string())),
                                            },
                                            SwitchAppearanceConfig {
                                                background_config: BackgroundType::Image(
                                                    ImageConfig::default()
                                                        .cite_texture(Some("Start".to_string()))
                                                        .overlay_color(Some([100, 100, 100])),
                                                ),
                                                text_config: TextConfig::default(),
                                                hint_text_config: TextConfig::default()
                                                    .content(Some(" 开始计时 ".to_string())),
                                            },
                                            SwitchAppearanceConfig {
                                                background_config: BackgroundType::Image(
                                                    ImageConfig::default()
                                                        .cite_texture(Some("Pause".to_string()))
                                                        .overlay_color(Some([255, 255, 255])),
                                                ),
                                                text_config: TextConfig::default(),
                                                hint_text_config: TextConfig::default()
                                                    .content(Some(" 暂停计时 ".to_string())),
                                            },
                                            SwitchAppearanceConfig {
                                                background_config: BackgroundType::Image(
                                                    ImageConfig::default()
                                                        .cite_texture(Some("Pause".to_string()))
                                                        .overlay_color(Some([100, 100, 100])),
                                                ),
                                                text_config: TextConfig::default(),
                                                hint_text_config: TextConfig::default()
                                                    .content(Some(" 暂停计时 ".to_string())),
                                            },
                                        ]),
                                    ui,
                                    ctx,
                                )
                                .unwrap();
                            let stop = self.inner.check_switch_data("Stop").unwrap();
                            if stop.switched {
                                state = 2;
                                let focus_time = self.string_translator(
                                    self.inner
                                        .get_variable::<[u8; 3]>("FocusTime")
                                        .unwrap()
                                        .unwrap(),
                                );
                                let text = self
                                    .inner
                                    .get_resource_mut::<Text>("Timer", "rust_constructor::Text")
                                    .unwrap();
                                text.content = format!(
                                    "{}:{}:{}",
                                    focus_time[0], focus_time[1], focus_time[2]
                                );
                                let start = self
                                    .inner
                                    .get_resource_mut::<Switch>("Start", "rust_constructor::Switch")
                                    .unwrap();
                                start.state = 0;
                            };
                            let start = self.inner.check_switch_data("Start").unwrap();
                            if start.state == 1 {
                                if start.switched {
                                    self.inner.reset_split_time("StartTime").unwrap();
                                };
                                let mut total_time = self
                                    .inner
                                    .get_variable::<[u8; 3]>("RemainingTime")
                                    .unwrap()
                                    .unwrap();
                                if self.inner.timer.now_time
                                    - self.inner.get_split_time("StartTime").unwrap()[1]
                                    + self
                                        .inner
                                        .get_variable::<f32>("PauseCorrection")
                                        .unwrap()
                                        .unwrap()
                                    >= 1_f32
                                {
                                    self.inner
                                        .modify_variable("PauseCorrection", Some(0_f32))
                                        .unwrap();
                                    self.inner.reset_split_time("StartTime").unwrap();
                                    if total_time[2] == 0 {
                                        if total_time[1] == 0 {
                                            if total_time[0] == 0 {
                                                if state == 3 {
                                                    state += 1;
                                                } else {
                                                    state -= 2;
                                                };
                                            } else {
                                                total_time[0] -= 1;
                                                total_time[1] += 59;
                                                total_time[2] += 59;
                                            }
                                        } else {
                                            total_time[1] -= 1;
                                            total_time[2] += 59;
                                        };
                                    } else {
                                        total_time[2] -= 1;
                                        if total_time == [0, 0, 0] {
                                            if state == 3 {
                                                state += 1;
                                            } else {
                                                state -= 2;
                                            };
                                        };
                                    };
                                    self.inner
                                        .modify_variable(
                                            "RemainingTime",
                                            Some(if total_time != [0, 0, 0] {
                                                total_time
                                            } else {
                                                self.inner
                                                    .get_variable::<[u8; 3]>("BreakTime")
                                                    .unwrap()
                                                    .unwrap()
                                            }),
                                        )
                                        .unwrap();
                                    let time = if total_time != [0, 0, 0] {
                                        self.string_translator(total_time)
                                    } else if state == 4 {
                                        self.string_translator(
                                            self.inner
                                                .get_variable::<[u8; 3]>("BreakTime")
                                                .unwrap()
                                                .unwrap(),
                                        )
                                    } else {
                                        self.string_translator(
                                            self.inner
                                                .get_variable::<[u8; 3]>("FocusTime")
                                                .unwrap()
                                                .unwrap(),
                                        )
                                    };
                                    let text = self
                                        .inner
                                        .get_resource_mut::<Text>("Timer", "rust_constructor::Text")
                                        .unwrap();
                                    text.content = format!("{}:{}:{}", time[0], time[1], time[2]);
                                    if total_time == [0, 0, 0] && state == 2 {
                                        let start = self
                                            .inner
                                            .get_resource_mut::<Switch>(
                                                "Start",
                                                "rust_constructor::Switch",
                                            )
                                            .unwrap();
                                        start.state = 0;
                                    };
                                };
                            } else if start.switched {
                                self.inner
                                    .modify_variable(
                                        "PauseCorrection",
                                        Some(
                                            self.inner
                                                .get_variable::<f32>("PauseCorrection")
                                                .unwrap()
                                                .unwrap()
                                                + self.inner.timer.now_time
                                                - self.inner.get_split_time("StartTime").unwrap()
                                                    [1],
                                        ),
                                    )
                                    .unwrap();
                            };
                        }
                        _ => {}
                    }
                    self.inner.modify_variable("State", Some(state)).unwrap();
                    self.inner
                        .use_resource("Timer", "rust_constructor::Text", ui, ctx)
                        .unwrap();
                    let text = self
                        .inner
                        .get_resource_mut::<Text>("Hint", "rust_constructor::Text")
                        .unwrap();
                    text.content = match state {
                        0 => " 专注时长 ".to_string(),
                        1 => " 休息时长 ".to_string(),
                        2 => " Pomodoro-Timer ".to_string(),
                        3 => " 专注时间 ".to_string(),
                        4 => " 休息时间 ".to_string(),
                        _ => "???".to_string(),
                    };
                });
            }
            _ => {
                self.inner.switch_page("Launch").unwrap();
            }
        };
    }
}
