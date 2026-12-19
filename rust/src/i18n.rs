//! Textos de la interfaz en español (principal), inglés y chino simplificado.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Idioma {
    Es,
    En,
    Zh,
}

impl Idioma {
    pub fn desde_clave(s: &str) -> Self {
        match s {
            "en" => Self::En,
            "zh" | "zh-CN" => Self::Zh,
            _ => Self::Es,
        }
    }
    pub fn clave(&self) -> &'static str {
        match self {
            Self::Es => "es",
            Self::En => "en",
            Self::Zh => "zh-CN",
        }
    }
}

pub fn t(idioma: Idioma, clave: &str) -> &'static str {
    let (es, en, zh) = match clave {
        "titulo" => ("MascotaIA", "MascotaIA", "MascotaIA"),
        "trabajando" => ("Trabajando", "Working", "工作中"),
        "esperando" => ("Esperando tu respuesta", "Waiting for you", "等你回复"),
        "error" => ("Algo ha fallado", "Something failed", "出错了"),
        "reposo" => ("En reposo", "Resting", "休息中"),
        "terminado" => ("Terminado", "Finished", "已完成"),
        "sin_lectura" => ("Sin lectura", "No reading", "无数据"),
        "sin_mensaje" => (
            "Todavía ningún agente me ha avisado.",
            "No agent has reported yet.",
            "还没有智能体通知我。",
        ),
        "agente" => ("Agente", "Agent", "智能体"),
        "mascota" => ("Mascota", "Pet", "宠物"),
        "idioma" => ("Idioma", "Language", "语言"),
        "uso" => ("Uso de tokens", "Token usage", "令牌用量"),
        "fuente" => ("Fuente", "Source", "来源"),
        "recordatorios" => ("Recordatorios", "Reminders", "提醒"),
        "nuevo_recordatorio" => ("Nuevo recordatorio…", "New reminder…", "新提醒…"),
        "minutos" => ("min", "min", "分钟"),
        "anadir" => ("Añadir", "Add", "添加"),
        "sin_recordatorios" => ("Sin recordatorios.", "No reminders.", "没有提醒。"),
        "recordatorio" => ("Recordatorio", "Reminder", "提醒"),
        "entendido" => ("Entendido", "Got it", "知道了"),
        "cerrar" => ("Cerrar", "Close", "关闭"),
        "panel" => ("Panel", "Panel", "面板"),
        "siempre_visible" => (
            "Siempre visible (en Hyprland puede necesitar la regla de ventana del README)",
            "Always on top (Hyprland may need the window rule from the README)",
            "始终置顶（Hyprland 可能需要 README 中的窗口规则）",
        ),
        "arrastra" => (
            "Arrastra la mascota para moverla. Clic para cambiar su expresión; botón ▢ para el panel.",
            "Drag the pet to move it. Click to change her expression; ▢ button for the panel.",
            "拖动宠物移动它。点击更换表情；▢ 按钮打开面板。",
        ),
        "expresiones" => ("Expresiones de cara", "Face expressions", "面部表情"),
        "feliz" => ("Feliz", "Happy", "开心"),
        "guino" => ("Guiño", "Wink", "眨眼"),
        "sorprendida" => ("Sorprendida", "Surprised", "惊讶"),
        "dormida" => ("Dormida", "Sleepy", "困倦"),
        "enfadada" => ("Enfadada", "Angry", "生气"),
        "concentrada" => ("Concentrada", "Focused", "专注"),
        "tamano" => ("Tamaño de la mascota", "Pet size", "宠物大小"),
        "tokens_entrada" => ("entrada", "input", "输入"),
        "tokens_salida" => ("salida", "output", "输出"),
        "tokens_total" => ("total", "total", "总计"),
        _ => return clave_static(clave),
    };
    match idioma {
        Idioma::Es => es,
        Idioma::En => en,
        Idioma::Zh => zh,
    }
}

fn clave_static(clave: &str) -> &'static str {
    // Clave desconocida: se devuelve tal cual filtrando a 'static solo en
    // este camino de error; las claves reales están en la tabla de arriba.
    Box::leak(clave.to_string().into_boxed_str())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn tres_idiomas() {
        for clave in ["trabajando", "esperando", "error", "reposo", "sin_lectura"] {
            assert_ne!(t(Idioma::Es, clave), t(Idioma::En, clave));
            assert!(!t(Idioma::Zh, clave).is_empty());
        }
        assert_eq!(Idioma::desde_clave("zh-CN"), Idioma::Zh);
        assert_eq!(Idioma::desde_clave("xx"), Idioma::Es);
    }
}
