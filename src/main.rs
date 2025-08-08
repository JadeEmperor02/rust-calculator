#[allow(unused_attributes)]
use eframe::{ egui };
use std::ops::{ Add, Sub, Mul, Div };
use std::fmt;

pub trait Numeric: Add<Output = Self> +
    Sub<Output = Self> +
    Mul<Output = Self> +
    Div<Output = Self> +
    Copy +
    PartialEq +
    Default
{
    fn is_zero(self) -> bool;
}

// impl Numeric for i32 {
//     fn is_zero(self) -> bool {
//         self == 0
//     }
// }
// impl Numeric for i64 {
//     fn is_zero(self) -> bool {
//         self == 0
//     }
// }
// impl Numeric for u32 {
//     fn is_zero(self) -> bool {
//         self == 0
//     }
// }
// impl Numeric for u64 {
//     fn is_zero(self) -> bool {
//         self == 0
//     }
// }
// impl Numeric for f32 {
//     fn is_zero(self) -> bool {
//         self == 0.0
//     }
// }
impl Numeric for f64 {
    fn is_zero(self) -> bool {
        self == 0.0
    }
}

#[derive(Debug)]
struct Values<T: Numeric> {
    x: T,
    y: T,
}

struct CalculatorApp {
    x: f64,
    y: f64,
    result: String,
}

impl<T> Values<T> where T: Numeric {
    fn add(&self) -> T {
        self.x + self.y // Or whatever logic suits your calculator
    }
    fn mul(&self) -> T {
        self.x * self.y
    }
    fn sub(&self) -> T {
        self.x - self.y
    }
    fn div(&self) -> Result<T, String> {
        if self.x.is_zero() || self.y.is_zero() {
            Err(String::from("division by zero detected"))
        } else {
            Ok(self.x / self.y)
        }
    }
}

impl<T> fmt::Display for Values<T> where T: Numeric + fmt::Display {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl Default for CalculatorApp {
    fn default() -> Self {
        Self { x: 0.0, y: 0.0, result: String::new() }
    }
}

impl eframe::App for CalculatorApp {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("🧮 Rust GUI Calculator");
            ui.horizontal(|ui| {
                ui.label("First Value: ");
                ui.add(egui::DragValue::new(&mut self.x));
            });
            ui.horizontal(|ui| {
                ui.label("Second Value: ");
                ui.add(egui::DragValue::new(&mut self.y));
            });
            let values = Values { x: self.x, y: self.y };
            ui.horizontal(|ui| {
                if ui.button("Add").clicked() {
                    self.result = format!("Result: {}", values.add());
                }
                if ui.button("Substract").clicked() {
                    self.result = format!("Result: {}", values.sub());
                }
                if ui.button("Multiply").clicked() {
                    self.result = format!("Result: {}", values.mul());
                }
                if ui.button("Divide").clicked() {
                    match values.div() {
                        Ok(v) => {
                            self.result = format!("Result: {}", v);
                        }
                        Err(e) => {
                            self.result = e;
                        }
                    }
                }
            });
            ui.separator();
            ui.label(&self.result);
        });
    }
}

fn main() {
    let native_options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu, // Use desktop OpenGL via Wgpu
        ..Default::default()
    };

    let result = eframe::run_native(
        "Rust Calculator",
        native_options,
        Box::new(|_cc: &eframe::CreationContext<'_>| { Ok(Box::new(CalculatorApp::default())) })
    );

    if let Err(e) = result {
        eprintln!("App failed to launch: {}", e);
    }
}
