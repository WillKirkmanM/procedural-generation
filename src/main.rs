use eframe::egui;
use egui::{Color32, ColorImage, TextureHandle};
use noise::{NoiseFn, Perlin};
use rand::Rng;

// Constants for the generated image dimensions
const IMG_WIDTH: usize = 512;
const IMG_HEIGHT: usize = 512;

/// The main application struct that holds the state.
struct ProceduralApp {
    noise: Perlin,
    seed: u32,
    scale: f64,
    // The texture handle is egui's way of managing the image on the GPU.
    texture: Option<TextureHandle>,
    // The ColorImage is the raw pixel data on the CPU.
    image: ColorImage,
}

impl Default for ProceduralApp {
    /// Create the application with default values and generate the first image.
    fn default() -> Self {
        let seed = rand::rng().random();
        let noise = Perlin::new(seed);

        Self {
            noise,
            seed,
            scale: 0.02,
            texture: None,
            // Create an empty image buffer to start with.
            image: ColorImage::new(
                [IMG_WIDTH, IMG_HEIGHT],
                vec![Color32::BLACK; IMG_WIDTH * IMG_HEIGHT],
            ),
        }
    }
}

impl ProceduralApp {
    /// The core procedural generation logic.
    /// This populates the `image` buffer with new data.
    fn generate_texture_data(&mut self) {
        // Update the noise generator with the current seed.
        self.noise = Perlin::new(self.seed);

        for y in 0..IMG_HEIGHT {
            for x in 0..IMG_WIDTH {
                let nx = x as f64 * self.scale;
                let ny = y as f64 * self.scale;

                // Get noise value in [-1.0, 1.0].
                let value = self.noise.get([nx, ny]);

                // Normalize to grayscale [0, 255].
                let gray = ((value + 1.0) * 127.5).round() as u8;

                // Set the pixel in the ColorImage.
                self.image[(x, y)] = Color32::from_gray(gray);
            }
        }
    }
}

impl eframe::App for ProceduralApp {
    /// This `update` function is called on every frame.
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // On the first frame, generate the initial texture data.
        if self.texture.is_none() {
            self.generate_texture_data();
        }

        // Get or create the texture handle, but clone it so we don't hold a borrow into `self`.
        let mut texture = self.texture.get_or_insert_with(|| {
            ctx.load_texture(
                "perlin-noise-texture", // A unique name for the texture.
                self.image.clone(),
                Default::default(),
            )
        }).clone();

        // This flag will tell us if we need to regenerate the texture.
        let mut needs_regeneration = false;

        // --- UI Layout ---
        egui::SidePanel::left("controls").show(ctx, |ui| {
            ui.heading("Controls");
            ui.separator();

            ui.label("Adjust the noise parameters:");

            // A slider for the 'scale' property.
            // Using a logarithmic slider feels more natural for "zoom" levels.
            let scale_slider = ui.add(
                egui::Slider::new(&mut self.scale, 0.001..=0.1)
                    .text("Scale")
                    .logarithmic(true),
            );
            if scale_slider.changed() {
                needs_regeneration = true;
            }

            // A draggable value for the seed.
            let seed_drag = ui.add(egui::DragValue::new(&mut self.seed).speed(1.0));
            if seed_drag.changed() {
                needs_regeneration = true;
            }

            // A button to generate a new random seed.
            if ui.button("Generate Random Seed").clicked() {
                self.seed = rand::rng().random();
                needs_regeneration = true;
            }
        });

        // The main panel where the image will be displayed.
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Procedural Noise Generation");
            ui.label("The image below is generated in real-time.");
            ui.separator();

            // Center the image and make it fill the available space.
            ui.centered_and_justified(|ui| {
                ui.add(egui::Image::new(&texture));
            });
        });

        // If any of the controls were changed, regenerate and update the texture.
        if needs_regeneration {
            println!("Regenerating texture with seed: {}, scale: {}", self.seed, self.scale);
            self.generate_texture_data();
            // Upload the new image data to the GPU texture.
            texture.set(self.image.clone(), Default::default());
        }
    }
}

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        ..Default::default()
    };
    
    eframe::run_native(
        "Procedural Generation",
        options,
        Box::new(|_cc| Ok(Box::<ProceduralApp>::default())),
    )
}