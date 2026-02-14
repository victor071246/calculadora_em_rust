use eframe::egui;

#[derive(Default)]
struct CalculatorApp {
    display: String,
    current: f64,
    operand: f64,
    operator: Option<char>,
    input_mode: bool,
    history: Vec<String>
}

impl eframe::App for CalculatorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        //Suporte teclado básico
        if let Some(char) = ctx.input().events.last().and_then(|e| {
            if let egui::Event::Text(text) = e { Some(text.chars().next()) } else {
                None
            }
        }) {
            match char {
                '0'..='9' | '.' => self.input(char_to_string().as_str()),
                '+' | '-' | '*' | '/' => self.set_operator(char),
                '^' => self.set_operator('^'),
                '\n' | '=' => self.calculate(),
                'c' | 'C' => self.clear(),
                _ => {},
            }

            egui::CentralPanel::default().show(ctx, |ui| {
                ui.with_layout(egui::Layout::top_down_justified(egui::Align::Center), |ui| {
                    ui.heading("Calculadora Científica");

                    // Display grande

                    ui.label(egui::RichText::new(&self.display).size(40.0).monospace());

                    // Grid botões (4x4 + extras)
                    ui.horizontal(|ui| {
                        if ui.button("7").clicked() { self.input("7"); }
                        if ui.button("8").clicked() { self.input("8"); }
                        if ui.button("9").clicked() { self.input("9"); }
                        if ui.button("/").clicked() { self.set_operator('/'); }
                    });
                })
            })
        }
    }
}

fn main() {
    println!("Hello, world!");
}
