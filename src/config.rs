use std::fs;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrosshairStyle {
    Cross,
    Dot,
    CrossDot,
    Circle,
    CircleDot,
    TShape,
    XCross,
    CompactCross,
}

impl CrosshairStyle {
    pub const ALL: [CrosshairStyle; 8] = [
        CrosshairStyle::Cross,
        CrosshairStyle::Dot,
        CrosshairStyle::CrossDot,
        CrosshairStyle::Circle,
        CrosshairStyle::CircleDot,
        CrosshairStyle::TShape,
        CrosshairStyle::XCross,
        CrosshairStyle::CompactCross,
    ];

    pub fn name(self) -> &'static str {
        match self {
            CrosshairStyle::Cross => "Cruz",
            CrosshairStyle::Dot => "Punto",
            CrosshairStyle::CrossDot => "Cruz + Punto",
            CrosshairStyle::Circle => "Circulo",
            CrosshairStyle::CircleDot => "Circulo + Punto",
            CrosshairStyle::TShape => "Forma T",
            CrosshairStyle::XCross => "Equis (X)",
            CrosshairStyle::CompactCross => "Cruz compacta (Pro)",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            CrosshairStyle::Cross => "cross",
            CrosshairStyle::Dot => "dot",
            CrosshairStyle::CrossDot => "cross_dot",
            CrosshairStyle::Circle => "circle",
            CrosshairStyle::CircleDot => "circle_dot",
            CrosshairStyle::TShape => "t_shape",
            CrosshairStyle::XCross => "x_cross",
            CrosshairStyle::CompactCross => "compact_cross",
        }
    }

    pub fn from_key(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "cross" | "cruz" => Some(CrosshairStyle::Cross),
            "dot" | "punto" => Some(CrosshairStyle::Dot),
            "cross_dot" | "crossdot" | "cruz_punto" => Some(CrosshairStyle::CrossDot),
            "circle" | "circulo" => Some(CrosshairStyle::Circle),
            "circle_dot" | "circledot" | "circulo_punto" => Some(CrosshairStyle::CircleDot),
            "t_shape" | "tshape" | "t" => Some(CrosshairStyle::TShape),
            "x_cross" | "xcross" | "x" => Some(CrosshairStyle::XCross),
            "compact_cross" | "compactcross" | "pro" | "valorant" | "cs" => {
                Some(CrosshairStyle::CompactCross)
            }
            _ => None,
        }
    }

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&s| s == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub fn to_hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    pub fn from_hex(s: &str) -> Option<Self> {
        let hex = s.trim().trim_start_matches('#');
        if hex.len() != 6 {
            return None;
        }
        let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
        let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
        let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
        Some(Self { r, g, b })
    }
}

pub const COLOR_PRESETS: [(&str, Color); 8] = [
    ("Verde neon", Color::rgb(0, 255, 102)),
    ("Cian", Color::rgb(0, 240, 255)),
    ("Rojo", Color::rgb(255, 45, 45)),
    ("Amarillo", Color::rgb(255, 230, 0)),
    ("Magenta", Color::rgb(255, 0, 220)),
    ("Blanco", Color::rgb(255, 255, 255)),
    ("Naranja", Color::rgb(255, 130, 0)),
    ("Negro", Color::rgb(0, 0, 0)),
];

#[derive(Clone, Debug)]
pub struct Config {
    pub visible: bool,
    pub style: CrosshairStyle,
    pub color: Color,
    pub size: i32,
    pub thickness: i32,
    pub gap: i32,
    pub dot_radius: i32,
    pub outline: bool,
    pub outline_thickness: i32,
    pub opacity: u8,
    pub offset_x: i32,
    pub offset_y: i32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            visible: true,
            style: CrosshairStyle::CompactCross,
            color: COLOR_PRESETS[1].1, // Cian
            size: 6,
            thickness: 2,
            gap: 4,
            dot_radius: 1,
            outline: true,
            outline_thickness: 1,
            opacity: 255,
            offset_x: 0,
            offset_y: 0,
        }
    }
}

impl Config {
    pub fn config_path() -> PathBuf {
        let mut path = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("."));
        path.set_file_name("crosshair.cfg");
        path
    }

    pub fn load() -> Self {
        let mut cfg = Self::default();
        let path = Self::config_path();
        let Ok(content) = fs::read_to_string(path) else {
            return cfg;
        };

        for raw_line in content.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let key = k.trim().to_ascii_lowercase();
            let val = v.trim();
            match key.as_str() {
                "visible" => {
                    if let Some(b) = parse_bool(val) {
                        cfg.visible = b;
                    }
                }
                "style" => {
                    if let Some(s) = CrosshairStyle::from_key(val) {
                        cfg.style = s;
                    }
                }
                "color" => {
                    if let Some(c) = Color::from_hex(val) {
                        cfg.color = c;
                    }
                }
                "size" => {
                    if let Ok(n) = val.parse::<i32>() {
                        cfg.size = n.clamp(2, 60);
                    }
                }
                "thickness" => {
                    if let Ok(n) = val.parse::<i32>() {
                        cfg.thickness = n.clamp(1, 12);
                    }
                }
                "gap" => {
                    if let Ok(n) = val.parse::<i32>() {
                        cfg.gap = n.clamp(0, 40);
                    }
                }
                "dot_radius" => {
                    if let Ok(n) = val.parse::<i32>() {
                        cfg.dot_radius = n.clamp(1, 12);
                    }
                }
                "outline" => {
                    if let Some(b) = parse_bool(val) {
                        cfg.outline = b;
                    }
                }
                "outline_thickness" => {
                    if let Ok(n) = val.parse::<i32>() {
                        cfg.outline_thickness = n.clamp(1, 4);
                    }
                }
                "opacity" => {
                    if let Ok(n) = val.parse::<u8>() {
                        cfg.opacity = n.clamp(30, 255);
                    }
                }
                "offset_x" => {
                    if let Ok(n) = val.parse::<i32>() {
                        cfg.offset_x = n.clamp(-1000, 1000);
                    }
                }
                "offset_y" => {
                    if let Ok(n) = val.parse::<i32>() {
                        cfg.offset_y = n.clamp(-1000, 1000);
                    }
                }
                _ => {}
            }
        }
        cfg
    }

    pub fn save(&self) {
        let content = format!(
            "# Configuracion de RustHair\n\
             # Edita estos valores y reinicia (o usa el menu de la bandeja > Recargar config)\n\
             visible={}\n\
             style={}\n\
             color={}\n\
             size={}\n\
             thickness={}\n\
             gap={}\n\
             dot_radius={}\n\
             outline={}\n\
             outline_thickness={}\n\
             opacity={}\n\
             offset_x={}\n\
             offset_y={}\n",
            self.visible,
            self.style.key(),
            self.color.to_hex(),
            self.size,
            self.thickness,
            self.gap,
            self.dot_radius,
            self.outline,
            self.outline_thickness,
            self.opacity,
            self.offset_x,
            self.offset_y
        );
        let _ = fs::write(Self::config_path(), content);
    }

    pub fn cycle_color(&mut self) {
        let current = COLOR_PRESETS.iter().position(|&(_, c)| c == self.color);
        let next_idx = match current {
            Some(i) => (i + 1) % COLOR_PRESETS.len(),
            None => 0,
        };
        self.color = COLOR_PRESETS[next_idx].1;
    }

    pub fn canvas_size(&self) -> i32 {
        let base = (self.gap + self.size + self.outline_thickness + 8) * 2 + self.thickness + 8;
        let dim = base.clamp(33, 241);
        // Mantener siempre dimension impar para simetria perfecta respecto al pixel central
        if dim % 2 == 0 { dim + 1 } else { dim }
    }
}

fn parse_bool(s: &str) -> Option<bool> {
    match s.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "si" | "on" => Some(true),
        "false" | "0" | "no" | "off" => Some(false),
        _ => None,
    }
}
