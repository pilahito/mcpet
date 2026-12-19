//! MascotaIA: mascota de escritorio en Rust para Linux/TitanOS.
//! Modos: (sin argumentos) ventana mascota · `mcp` servidor MCP stdio ·
//! `avisar <agente> <estado> [mensaje]` · `doctor` comprobación honesta.

use mascota_ia::modelo::{self, Estado, EstadoAgente};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("mcp") => {
            if let Err(e) = mascota_ia::mcp::servir_stdio() {
                eprintln!("MCP terminó con error: {e}");
                std::process::exit(1);
            }
        }
        Some("avisar") => avisar(&args[1..]),
        Some("doctor") => doctor(),
        Some("--help") | Some("-h") | Some("ayuda") => ayuda(),
        Some(otro) => {
            eprintln!("Modo desconocido: {otro}\n");
            ayuda();
            std::process::exit(2);
        }
        None => ventana(),
    }
}

fn ayuda() {
    println!(
        "MascotaIA {}\n\nUso:\n  mascota-ia                 Abre la mascota de escritorio\n  mascota-ia mcp             Servidor MCP por stdio (Claude, agy, otros)\n  mascota-ia avisar <agente> <estado> [mensaje]\n                             agentes: claude agy codex gemini cursor opencode otro\n                             estados: trabajando esperando error reposo terminado\n  mascota-ia doctor          Comprueba estado, rutas y agentes conocidos",
        env!("CARGO_PKG_VERSION")
    );
}

fn avisar(args: &[String]) {
    let (Some(agente), Some(estado_txt)) = (args.first(), args.get(1)) else {
        eprintln!("Uso: mascota-ia avisar <agente> <estado> [mensaje]");
        std::process::exit(2);
    };
    if !modelo::agente_valido(agente) {
        eprintln!("Agente no válido: {agente}");
        std::process::exit(2);
    }
    let Some(estado) = EstadoAgente::desde_texto(estado_txt) else {
        eprintln!("Estado no válido: {estado_txt}");
        std::process::exit(2);
    };
    let mensaje = args[2..].join(" ");
    let mut e = Estado::cargar();
    e.aplicar_aviso(agente, estado, &mensaje, "");
    e.fuente = "manual".into();
    match e.guardar() {
        Ok(()) => println!("Mascota avisada: {agente} está {}.", estado.clave()),
        Err(err) => {
            eprintln!("No se pudo guardar: {err}");
            std::process::exit(1);
        }
    }
}

fn doctor() {
    let ruta = modelo::ruta_estado();
    let e = Estado::cargar();
    println!("MascotaIA {} — doctor", env!("CARGO_PKG_VERSION"));
    println!("Fichero de estado: {}", ruta.display());
    println!(
        "Estado actual: {} / {} ({})",
        modelo::nombre_agente(&e.agente),
        e.estado.clave(),
        modelo::hace_cuanto(e.actualizado_unix, modelo::ahora_unix())
    );
    match &e.uso {
        Some(u) => println!(
            "Uso: {} tokens · fuente: {} · {}",
            u.total().map(|n| n.to_string()).unwrap_or_else(|| "Sin lectura".into()),
            u.fuente,
            modelo::formatear_hora(u.actualizado_unix)
        ),
        None => println!("Uso: Sin lectura (ningún agente ha registrado tokens)."),
    }
    println!("Recordatorios pendientes: {}", e.recordatorios.iter().filter(|r| !r.avisado).count());
    println!("Agentes conocidos: claude, agy (Google Antigravity), codex, gemini, cursor, opencode, otro.");
    println!("Sesión: XDG_SESSION_TYPE={} WAYLAND_DISPLAY={}",
        std::env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "Sin lectura".into()),
        std::env::var("WAYLAND_DISPLAY").unwrap_or_else(|_| "Sin lectura".into()));
    println!("Ventana siempre visible y transparencia: Sin verificar hasta probarla en TitanOS/Hyprland.");
}

#[cfg(not(feature = "gui"))]
fn ventana() {
    eprintln!("Esta compilación no lleva ventana (sin la característica gui). Usa `mascota-ia mcp` o compila con cargo build --release.");
    std::process::exit(2);
}

#[cfg(feature = "gui")]
fn ventana() {
    use eframe::egui;
    let opciones = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("MascotaIA")
            .with_inner_size([380.0, 620.0])
            .with_min_inner_size([300.0, 420.0])
            .with_transparent(true)
            .with_decorations(false)
            .with_always_on_top()
            .with_resizable(true),
        ..Default::default()
    };
    if let Err(e) = eframe::run_native(
        "MascotaIA",
        opciones,
        Box::new(|cc| Ok(Box::new(gui::App::nueva(cc)))),
    ) {
        eprintln!("No se pudo abrir la ventana: {e}");
        std::process::exit(1);
    }
}

#[cfg(feature = "gui")]
mod gui {
    use eframe::egui::{self, Color32, RichText, Rounding, Stroke};
    use mascota_ia::i18n::{t, Idioma};
    use mascota_ia::mascotas::{self, arte, Expresion, Mascota};
    use mascota_ia::modelo::{self, Estado};
    use serde::{Deserialize, Serialize};
    use std::path::PathBuf;
    use std::time::SystemTime;

    #[derive(Serialize, Deserialize)]
    struct Ajustes {
        mascota: String,
        idioma: String,
        panel_abierto: bool,
        #[serde(default = "tamano_defecto")]
        tamano: f32,
    }
    fn tamano_defecto() -> f32 {
        240.0
    }
    impl Default for Ajustes {
        fn default() -> Self {
            Self { mascota: "sirvienta-azul".into(), idioma: "es".into(), panel_abierto: true, tamano: tamano_defecto() }
        }
    }
    fn ruta_ajustes() -> PathBuf {
        let base = std::env::var("XDG_CONFIG_HOME")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into())).join(".config")
            });
        base.join("mascota-ia/ajustes.json")
    }

    pub struct App {
        estado: Estado,
        ajustes: Ajustes,
        mtime: Option<SystemTime>,
        nuevo_texto: String,
        nuevos_minutos: u64,
        aviso_recordatorio: Option<String>,
        inicio: std::time::Instant,
        texturas: std::collections::HashMap<String, egui::TextureHandle>,
        /// Expresión elegida a mano (clic en la mascota o panel); si no
        /// hay, la cara sigue al estado del agente.
        expresion_manual: Option<Expresion>,
        /// Cuándo caduca la expresión manual del clic (None = hasta que
        /// el agente cambie de estado).
        expresion_hasta: Option<std::time::Instant>,
        ultimo_estado: mascota_ia::modelo::EstadoAgente,
    }

    impl App {
        pub fn nueva(_cc: &eframe::CreationContext<'_>) -> Self {
            let ajustes = std::fs::read_to_string(ruta_ajustes())
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_default();
            Self {
                estado: Estado::cargar(),
                ajustes,
                mtime: None,
                nuevo_texto: String::new(),
                nuevos_minutos: 25,
                aviso_recordatorio: None,
                inicio: std::time::Instant::now(),
                texturas: std::collections::HashMap::new(),
                expresion_manual: None,
                expresion_hasta: None,
                ultimo_estado: mascota_ia::modelo::EstadoAgente::Reposo,
            }
        }
        fn idioma(&self) -> Idioma {
            Idioma::desde_clave(&self.ajustes.idioma)
        }
        fn guardar_ajustes(&self) {
            let ruta = ruta_ajustes();
            if let Some(dir) = ruta.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(ruta, serde_json::to_string_pretty(&self.ajustes).unwrap_or_default());
        }
        fn recargar_si_cambio(&mut self) {
            let mtime = std::fs::metadata(modelo::ruta_estado()).and_then(|m| m.modified()).ok();
            if mtime != self.mtime {
                self.mtime = mtime;
                self.estado = Estado::cargar();
            }
        }
        /// Textura del frame sprite (mascota + estado), decodificada una vez.
        fn textura_sprite(
            &mut self,
            ctx: &egui::Context,
            clave: &str,
            estado: mascota_ia::modelo::EstadoAgente,
        ) -> Option<egui::TextureHandle> {
            let nombre = format!("{clave}-{}", estado.clave());
            if let Some(t) = self.texturas.get(&nombre) {
                return Some(t.clone());
            }
            let png = mascotas::sprite_png(clave, estado)?;
            let img = image::load_from_memory(png).ok()?.to_rgba8();
            let (ancho, alto) = (img.width() as usize, img.height() as usize);
            let color = egui::ColorImage::from_rgba_unmultiplied([ancho, alto], img.as_raw());
            let textura = ctx.load_texture(&nombre, color, egui::TextureOptions::LINEAR);
            self.texturas.insert(nombre, textura.clone());
            Some(textura)
        }
        /// Textura del primer plano de cara (mascota + expresión).
        fn textura_cara(
            &mut self,
            ctx: &egui::Context,
            clave: &str,
            expresion: Expresion,
        ) -> Option<egui::TextureHandle> {
            let nombre = format!("cara-{clave}-{}", expresion.clave());
            if let Some(t) = self.texturas.get(&nombre) {
                return Some(t.clone());
            }
            let png = mascotas::cara_png(clave, expresion)?;
            let img = image::load_from_memory(png).ok()?.to_rgba8();
            let (ancho, alto) = (img.width() as usize, img.height() as usize);
            let color = egui::ColorImage::from_rgba_unmultiplied([ancho, alto], img.as_raw());
            let textura = ctx.load_texture(&nombre, color, egui::TextureOptions::LINEAR);
            self.texturas.insert(nombre, textura.clone());
            Some(textura)
        }
        /// Expresión actual: la manual si sigue vigente; si no, la del
        /// estado del agente.
        fn expresion_actual(&mut self) -> Expresion {
            if self.estado.estado != self.ultimo_estado {
                // El agente cambió de estado: la cara vuelve a seguirle.
                self.ultimo_estado = self.estado.estado;
                self.expresion_manual = None;
                self.expresion_hasta = None;
            }
            if let Some(hasta) = self.expresion_hasta {
                if std::time::Instant::now() >= hasta {
                    self.expresion_manual = None;
                    self.expresion_hasta = None;
                }
            }
            self.expresion_manual
                .unwrap_or_else(|| Expresion::desde_estado(self.estado.estado))
        }
        fn comprobar_recordatorios(&mut self) {
            let vencidos = self.estado.vencidos(modelo::ahora_unix());
            if let Some(r) = vencidos.into_iter().next() {
                self.aviso_recordatorio = Some(r.texto.clone());
                // Aviso del sistema si está disponible; si no, la burbuja basta.
                let _ = std::process::Command::new("notify-send")
                    .args(["MascotaIA", &r.texto])
                    .spawn();
                let _ = self.estado.guardar();
            }
        }
    }

    fn color_estado(e: mascota_ia::modelo::EstadoAgente) -> Color32 {
        use mascota_ia::modelo::EstadoAgente::*;
        match e {
            Trabajando => Color32::from_rgb(45, 212, 191),
            Esperando => Color32::from_rgb(250, 204, 21),
            Error => Color32::from_rgb(248, 113, 113),
            Reposo => Color32::from_rgb(148, 163, 184),
            Terminado => Color32::from_rgb(74, 222, 128),
        }
    }

    impl eframe::App for App {
        fn clear_color(&self, _visuales: &egui::Visuals) -> [f32; 4] {
            [0.0, 0.0, 0.0, 0.0] // transparente si el compositor lo permite
        }

        fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
            self.recargar_si_cambio();
            self.comprobar_recordatorios();
            ctx.request_repaint_after(std::time::Duration::from_millis(120));
            let idioma = self.idioma();
            let mascota: Mascota = mascotas::buscar(&self.ajustes.mascota);
            let tiempo = self.inicio.elapsed().as_secs_f64();
            let fondo = Color32::from_rgba_unmultiplied(13, 17, 28, 232);
            let tarjeta = Color32::from_rgba_unmultiplied(24, 31, 48, 240);
            let texto = Color32::from_rgb(241, 245, 249);
            let tenue = Color32::from_rgb(148, 163, 184);
            let expresion = self.expresion_actual();
            let cara_burbuja = if mascota.sprite {
                self.textura_cara(ctx, mascota.clave, expresion)
            } else {
                None
            };

            egui::CentralPanel::default()
                .frame(egui::Frame::none())
                .show(ctx, |ui| {
                    ui.visuals_mut().override_text_color = Some(texto);
                    // Burbuja de estado.
                    egui::Frame::none()
                        .fill(fondo)
                        .rounding(Rounding::same(16.0))
                        .stroke(Stroke::new(1.0_f32, color_estado(self.estado.estado)))
                        .inner_margin(egui::Margin::same(12.0))
                        .show(ui, |ui| {
                            // Primer plano de cara según estado/expresión.
                            ui.horizontal(|ui| {
                                if let Some(cara) = &cara_burbuja {
                                    ui.image(egui::load::SizedTexture::new(
                                        cara.id(),
                                        egui::vec2(64.0, 64.0),
                                    ));
                                } else {
                                    let (r, _) = ui.allocate_exact_size(
                                        egui::vec2(64.0, 64.0),
                                        egui::Sense::hover(),
                                    );
                                    arte::dibujar(ui.painter(), r, mascota, self.estado.estado, tiempo);
                                }
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new(t(idioma, expresion.clave()))
                                            .strong()
                                            .size(14.0),
                                    );
                                    ui.label(
                                        RichText::new(t(idioma, "expresiones"))
                                            .color(tenue)
                                            .size(11.0),
                                    );
                                });
                            });
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("●").color(color_estado(self.estado.estado)));
                                ui.label(
                                    RichText::new(format!(
                                        "{} · {}",
                                        modelo::nombre_agente(&self.estado.agente),
                                        t(idioma, self.estado.estado.clave())
                                    ))
                                    .strong()
                                    .size(15.0),
                                );
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.button("✕").on_hover_text(t(idioma, "cerrar")).clicked() {
                                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                                    }
                                    if ui.button("▢").on_hover_text(t(idioma, "panel")).clicked() {
                                        self.ajustes.panel_abierto = !self.ajustes.panel_abierto;
                                        self.guardar_ajustes();
                                    }
                                });
                            });
                            if !self.estado.tarea.is_empty() {
                                ui.label(RichText::new(&self.estado.tarea).color(tenue).size(12.0));
                            }
                            let mensaje = if self.estado.mensaje.is_empty() {
                                t(idioma, "sin_mensaje").to_string()
                            } else {
                                self.estado.mensaje.clone()
                            };
                            ui.label(RichText::new(mensaje).size(14.0));
                            ui.label(
                                RichText::new(format!(
                                    "{} · {}",
                                    if self.estado.fuente.is_empty() { t(idioma, "sin_lectura") } else { &self.estado.fuente },
                                    modelo::hace_cuanto(self.estado.actualizado_unix, modelo::ahora_unix())
                                ))
                                .color(tenue)
                                .size(11.0),
                            );
                            if let Some(aviso) = &self.aviso_recordatorio {
                                ui.separator();
                                ui.label(
                                    RichText::new(format!("⏰ {}: {aviso}", t(idioma, "recordatorio")))
                                        .color(Color32::from_rgb(250, 204, 21))
                                        .strong(),
                                );
                                if ui.button(t(idioma, "entendido")).clicked() {
                                    self.aviso_recordatorio = None;
                                    self.estado.limpiar_avisados();
                                    let _ = self.estado.guardar();
                                }
                            }
                        });

                    // Mascota arrastrable; clic cambia su expresión de cara.
                    let (rect, respuesta) =
                        ui.allocate_exact_size(egui::vec2(ui.available_width(), self.ajustes.tamano), egui::Sense::click_and_drag());
                    if respuesta.drag_started() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    }
                    if respuesta.clicked() {
                        // Clic: siguiente expresión durante unos segundos;
                        // luego la cara vuelve a seguir al agente.
                        self.expresion_manual = Some(expresion.siguiente());
                        self.expresion_hasta = Some(
                            std::time::Instant::now() + std::time::Duration::from_secs(4),
                        );
                    }
                    respuesta.context_menu(|ui| {
                        for m in mascotas::MASCOTAS {
                            if ui.button(m.nombre_es).clicked() {
                                self.ajustes.mascota = m.clave.to_string();
                                self.guardar_ajustes();
                                ui.close_menu();
                            }
                        }
                        ui.separator();
                        if ui.button(t(idioma, "cerrar")).clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    });
                    if mascota.sprite {
                        if let Some(textura) = self.textura_sprite(ctx, mascota.clave, self.estado.estado) {
                            // Animación por estado sobre el frame sprite.
                            let (dx, dy, escala) = match self.estado.estado {
                                mascota_ia::modelo::EstadoAgente::Trabajando => {
                                    (0.0, (tiempo * 6.0).sin() as f32 * 5.0, 1.0)
                                }
                                mascota_ia::modelo::EstadoAgente::Esperando => {
                                    ((tiempo * 2.2).sin() as f32 * 6.0, 0.0, 1.0)
                                }
                                mascota_ia::modelo::EstadoAgente::Error => {
                                    ((tiempo * 30.0).sin() as f32 * 2.5, 0.0, 1.0)
                                }
                                mascota_ia::modelo::EstadoAgente::Reposo => {
                                    (0.0, (tiempo * 1.4).sin() as f32 * 3.0, 1.0 + (tiempo * 1.4).sin() as f32 * 0.012)
                                }
                                mascota_ia::modelo::EstadoAgente::Terminado => {
                                    (0.0, -((tiempo * 5.0).sin().abs()) as f32 * 14.0, 1.0)
                                }
                            };
                            let lado = rect.height().min(rect.width()) * escala;
                            let centro = egui::pos2(rect.center().x + dx, rect.center().y + dy);
                            let destino = egui::Rect::from_center_size(centro, egui::vec2(lado, lado));
                            // Sombra suave bajo la mascota.
                            ui.painter().add(egui::Shape::ellipse_filled(
                                egui::pos2(rect.center().x, rect.bottom() - 10.0),
                                egui::vec2(lado * 0.3, 9.0),
                                Color32::from_rgba_unmultiplied(0, 0, 0, 80),
                            ));
                            ui.painter().image(
                                textura.id(),
                                destino,
                                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                                Color32::WHITE,
                            );
                        } else {
                            arte::dibujar(ui.painter(), rect, mascota, self.estado.estado, tiempo);
                        }
                    } else {
                        arte::dibujar(ui.painter(), rect, mascota, self.estado.estado, tiempo);
                    }
                    ui.label(RichText::new(t(idioma, "arrastra")).color(tenue).size(11.0));

                    if !self.ajustes.panel_abierto {
                        return;
                    }
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        egui::Frame::none()
                            .fill(fondo)
                            .rounding(Rounding::same(16.0))
                            .inner_margin(egui::Margin::same(12.0))
                            .show(ui, |ui| {
                                ui.label(RichText::new(t(idioma, "mascota")).strong());
                                ui.horizontal_wrapped(|ui| {
                                    for m in mascotas::MASCOTAS {
                                        let nombre = match idioma {
                                            Idioma::Es => m.nombre_es,
                                            Idioma::En => m.nombre_en,
                                            Idioma::Zh => m.nombre_zh,
                                        };
                                        let elegida = self.ajustes.mascota == m.clave;
                                        let marco = egui::Frame::none()
                                            .fill(if elegida { tarjeta } else { Color32::TRANSPARENT })
                                            .rounding(Rounding::same(10.0))
                                            .stroke(Stroke::new(
                                                if elegida { 1.5_f32 } else { 0.5_f32 },
                                                if elegida {
                                                    color_estado(self.estado.estado)
                                                } else {
                                                    tenue
                                                },
                                            ))
                                            .inner_margin(egui::Margin::same(4.0));
                                        let respuesta = marco
                                            .show(ui, |ui| {
                                                ui.vertical_centered(|ui| {
                                                    if m.sprite {
                                                        // Cara y cuerpo en la tarjeta.
                                                        ui.horizontal(|ui| {
                                                            if let Some(cara) = self.textura_cara(
                                                                ctx,
                                                                m.clave,
                                                                Expresion::Feliz,
                                                            ) {
                                                                ui.image(egui::load::SizedTexture::new(
                                                                    cara.id(),
                                                                    egui::vec2(46.0, 46.0),
                                                                ));
                                                            }
                                                            if let Some(textura) = self.textura_sprite(
                                                                ctx,
                                                                m.clave,
                                                                mascota_ia::modelo::EstadoAgente::Reposo,
                                                            ) {
                                                                ui.image(egui::load::SizedTexture::new(
                                                                    textura.id(),
                                                                    egui::vec2(46.0, 46.0),
                                                                ));
                                                            }
                                                        });
                                                    } else {
                                                        let (r, _) = ui.allocate_exact_size(
                                                            egui::vec2(58.0, 58.0),
                                                            egui::Sense::hover(),
                                                        );
                                                        arte::dibujar(
                                                            ui.painter(),
                                                            r,
                                                            *m,
                                                            mascota_ia::modelo::EstadoAgente::Reposo,
                                                            tiempo,
                                                        );
                                                    }
                                                    ui.label(RichText::new(nombre).size(11.0));
                                                });
                                            })
                                            .response;
                                        if respuesta.interact(egui::Sense::click()).clicked() {
                                            self.ajustes.mascota = m.clave.to_string();
                                            self.guardar_ajustes();
                                        }
                                    }
                                });
                                ui.horizontal(|ui| {
                                    ui.label(t(idioma, "tamano"));
                                    let deslizador = ui.add(
                                        egui::Slider::new(&mut self.ajustes.tamano, 140.0..=340.0)
                                            .suffix(" px"),
                                    );
                                    if deslizador.changed() {
                                        self.guardar_ajustes();
                                    }
                                });
                                if mascota.sprite {
                                    ui.separator();
                                    ui.label(RichText::new(t(idioma, "expresiones")).strong());
                                    ui.horizontal_wrapped(|ui| {
                                        for e in mascotas::EXPRESIONES {
                                            let elegida = expresion == *e;
                                            let marco = egui::Frame::none()
                                                .fill(if elegida { tarjeta } else { Color32::TRANSPARENT })
                                                .rounding(Rounding::same(10.0))
                                                .stroke(Stroke::new(
                                                    if elegida { 1.5_f32 } else { 0.5_f32 },
                                                    if elegida {
                                                        color_estado(self.estado.estado)
                                                    } else {
                                                        tenue
                                                    },
                                                ))
                                                .inner_margin(egui::Margin::same(4.0));
                                            let respuesta = marco
                                                .show(ui, |ui| {
                                                    ui.vertical_centered(|ui| {
                                                        if let Some(cara) =
                                                            self.textura_cara(ctx, mascota.clave, *e)
                                                        {
                                                            ui.image(egui::load::SizedTexture::new(
                                                                cara.id(),
                                                                egui::vec2(52.0, 52.0),
                                                            ));
                                                        }
                                                        ui.label(
                                                            RichText::new(t(idioma, e.clave())).size(11.0),
                                                        );
                                                    });
                                                })
                                                .response;
                                            if respuesta.interact(egui::Sense::click()).clicked() {
                                                // Elegida en el panel: se queda hasta
                                                // que el agente cambie de estado.
                                                self.expresion_manual = Some(*e);
                                                self.expresion_hasta = None;
                                            }
                                        }
                                    });
                                }
                                ui.separator();
                                ui.label(RichText::new(t(idioma, "agente")).strong());
                                ui.horizontal_wrapped(|ui| {
                                    for (clave, nombre) in modelo::AGENTES {
                                        if ui
                                            .selectable_label(self.estado.agente == *clave, *nombre)
                                            .clicked()
                                        {
                                            self.estado.agente = clave.to_string();
                                            let _ = self.estado.guardar();
                                        }
                                    }
                                });
                                ui.separator();
                                ui.label(RichText::new(t(idioma, "uso")).strong());
                                match &self.estado.uso {
                                    Some(u) => {
                                        egui::Frame::none()
                                            .fill(tarjeta)
                                            .rounding(Rounding::same(10.0))
                                            .inner_margin(egui::Margin::same(8.0))
                                            .show(ui, |ui| {
                                                ui.label(format!(
                                                    "{} {} · {} {} · {} {}",
                                                    u.tokens_entrada.map(|n| n.to_string()).unwrap_or_else(|| "—".into()),
                                                    t(idioma, "tokens_entrada"),
                                                    u.tokens_salida.map(|n| n.to_string()).unwrap_or_else(|| "—".into()),
                                                    t(idioma, "tokens_salida"),
                                                    u.total().map(|n| n.to_string()).unwrap_or_else(|| t(idioma, "sin_lectura").into()),
                                                    t(idioma, "tokens_total")
                                                ));
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{}: {} · {}",
                                                        t(idioma, "fuente"),
                                                        u.fuente,
                                                        modelo::formatear_hora(u.actualizado_unix)
                                                    ))
                                                    .color(tenue)
                                                    .size(11.0),
                                                );
                                            });
                                    }
                                    None => {
                                        ui.label(RichText::new(t(idioma, "sin_lectura")).color(tenue));
                                    }
                                }
                                ui.separator();
                                ui.label(RichText::new(t(idioma, "recordatorios")).strong());
                                let pendientes: Vec<_> =
                                    self.estado.recordatorios.iter().filter(|r| !r.avisado).cloned().collect();
                                if pendientes.is_empty() {
                                    ui.label(RichText::new(t(idioma, "sin_recordatorios")).color(tenue));
                                }
                                for r in &pendientes {
                                    ui.horizontal(|ui| {
                                        ui.label(format!("⏰ {} · {}", r.texto, modelo::formatear_hora(r.vence_unix)));
                                        if ui.small_button("✕").clicked() {
                                            self.estado.recordatorios.retain(|x| x.id != r.id);
                                            let _ = self.estado.guardar();
                                        }
                                    });
                                }
                                ui.horizontal(|ui| {
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.nuevo_texto)
                                            .hint_text(t(idioma, "nuevo_recordatorio"))
                                            .desired_width(170.0),
                                    );
                                    ui.add(egui::DragValue::new(&mut self.nuevos_minutos).range(1..=10_080));
                                    ui.label(t(idioma, "minutos"));
                                    if ui.button(t(idioma, "anadir")).clicked()
                                        && !self.nuevo_texto.trim().is_empty()
                                    {
                                        let texto = self.nuevo_texto.trim().to_string();
                                        self.estado.anadir_recordatorio(&texto, self.nuevos_minutos);
                                        let _ = self.estado.guardar();
                                        self.nuevo_texto.clear();
                                    }
                                });
                                ui.separator();
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(t(idioma, "idioma")).strong());
                                    for (clave, nombre) in [("es", "Español"), ("en", "English"), ("zh-CN", "中文")] {
                                        if ui.selectable_label(self.ajustes.idioma == clave, nombre).clicked() {
                                            self.ajustes.idioma = clave.to_string();
                                            self.guardar_ajustes();
                                        }
                                    }
                                });
                                ui.label(RichText::new(t(idioma, "siempre_visible")).color(tenue).size(11.0));
                            });
                    });
                });
        }
    }
}
