use crossterm::style::Color;

use crate::syntax::TokenKind;

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::Rgb { r, g, b }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    pub name: &'static str,
    // Editor text area
    pub bg: Color,
    pub fg: Color,
    pub gutter_bg: Color,
    pub gutter_fg: Color,
    pub gutter_current_fg: Color,
    pub tilde_fg: Color,
    // Syntax highlighting
    pub syn_keyword: Color,
    pub syn_type: Color,
    pub syn_string: Color,
    pub syn_number: Color,
    pub syn_comment: Color,
    pub syn_function: Color,
    pub syn_macro: Color,
    // Highlights
    pub selection_bg: Color,
    pub selection_fg: Color,
    pub search_bg: Color,
    pub search_fg: Color,
    // Status bar
    pub status_bg: Color,
    pub status_fg: Color,
    pub status_pos_bg: Color,
    pub status_pos_fg: Color,
    pub mode_fg: Color,
    pub mode_normal: Color,
    pub mode_insert: Color,
    pub mode_visual: Color,
    pub mode_command: Color,
    pub mode_search: Color,
    // Command / message line
    pub cmd_bg: Color,
    pub cmd_fg: Color,
    pub cmd_info_fg: Color,
    pub cmd_accent_fg: Color,
    pub cmd_search_fg: Color,
    pub error_bg: Color,
    pub error_fg: Color,
}

pub const ALL_THEMES: &[Theme] = &[
    FOXVIM,
    GRUVBOX_DARK,
    GRUVBOX_HARD,
    GRUVBOX_SOFT,
    GRUVBOX_LIGHT,
    EVERFOREST_HARD,
    EVERFOREST_MEDIUM,
    EVERFOREST_SOFT,
    EVERFOREST_LIGHT,
    CATPPUCCIN_MOCHA,
    CATPPUCCIN_MACCHIATO,
    CATPPUCCIN_FRAPPE,
    CATPPUCCIN_LATTE,
    KANAGAWA_WAVE,
    KANAGAWA_DRAGON,
    KANAGAWA_LOTUS,
    TOKYONIGHT,
    DRACULA,
    NORD,
];

impl Default for Theme {
    fn default() -> Self {
        FOXVIM
    }
}

impl Theme {
    pub fn list_names() -> Vec<&'static str> {
        ALL_THEMES.iter().map(|t| t.name).collect()
    }

    pub const fn syntax_color(&self, kind: TokenKind) -> Color {
        match kind {
            TokenKind::Normal => self.fg,
            TokenKind::Keyword => self.syn_keyword,
            TokenKind::Type => self.syn_type,
            TokenKind::String => self.syn_string,
            TokenKind::Number => self.syn_number,
            TokenKind::Comment => self.syn_comment,
            TokenKind::Function => self.syn_function,
            TokenKind::Macro => self.syn_macro,
        }
    }

    pub fn by_name(raw: &str) -> Option<Theme> {
        let normalized: String = raw
            .trim()
            .to_lowercase()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join("-")
            .replace('_', "-");

        let canonical = match normalized.as_str() {
            "default" | "fox" | "foxvim" => "foxvim",
            "gruvbox" | "gruvbox-dark" | "gruvbox-medium" | "gruvbox-dark-medium" => "gruvbox-dark",
            "gruvbox-hard" | "gruvbox-dark-hard" => "gruvbox-hard",
            "gruvbox-soft" | "gruvbox-dark-soft" => "gruvbox-soft",
            "gruvbox-light" => "gruvbox-light",
            "everforest" | "everforest-medium" | "everforest-dark" | "everforest-dark-medium" => {
                "everforest-medium"
            }
            "everforest-hard" | "everforest-dark-hard" => "everforest-hard",
            "everforest-soft" | "everforest-dark-soft" => "everforest-soft",
            "everforest-light" => "everforest-light",
            "catppuccin" | "catppucin" | "catppuccin-mocha" | "catppucin-mocha" | "mocha" => {
                "catppuccin-mocha"
            }
            "catppuccin-macchiato"
            | "catppucin-macchiato"
            | "catppuccin-machiato"
            | "catppucin-machiato"
            | "macchiato"
            | "machiato" => "catppuccin-macchiato",
            "catppuccin-frappe" | "catppucin-frappe" | "frappe" => "catppuccin-frappe",
            "catppuccin-latte" | "catppucin-latte" | "latte" => "catppuccin-latte",
            "kanagawa" | "kanagawa-wave" | "wave" => "kanagawa-wave",
            "kanagawa-dragon" | "dragon" => "kanagawa-dragon",
            "kanagawa-lotus" | "lotus" => "kanagawa-lotus",
            "tokyonight" | "tokyo-night" | "tokyo" => "tokyonight",
            "dracula" => "dracula",
            "nord" => "nord",
            other => other,
        };

        ALL_THEMES.iter().copied().find(|t| t.name == canonical)
    }

    pub fn next(&self) -> Theme {
        let idx = ALL_THEMES
            .iter()
            .position(|t| t.name == self.name)
            .unwrap_or(0);
        ALL_THEMES[(idx + 1) % ALL_THEMES.len()]
    }

    pub fn prev(&self) -> Theme {
        let idx = ALL_THEMES
            .iter()
            .position(|t| t.name == self.name)
            .unwrap_or(0);
        ALL_THEMES[(idx + ALL_THEMES.len() - 1) % ALL_THEMES.len()]
    }
}

// =============================================================================
// Built-in Colorschemes (authentic TrueColor UI + Syntax palettes)
// =============================================================================

pub const FOXVIM: Theme = Theme {
    name: "foxvim",
    bg: rgb(22, 25, 33),
    fg: rgb(226, 232, 240),
    gutter_bg: rgb(22, 25, 33),
    gutter_fg: rgb(88, 97, 118),
    gutter_current_fg: rgb(255, 158, 100),
    tilde_fg: rgb(65, 72, 92),
    syn_keyword: rgb(187, 154, 247),
    syn_type: rgb(125, 207, 255),
    syn_string: rgb(158, 206, 106),
    syn_number: rgb(255, 158, 100),
    syn_comment: rgb(96, 106, 132),
    syn_function: rgb(122, 162, 247),
    syn_macro: rgb(224, 175, 104),
    selection_bg: rgb(56, 78, 122),
    selection_fg: rgb(248, 250, 252),
    search_bg: rgb(255, 199, 119),
    search_fg: rgb(17, 19, 24),
    status_bg: rgb(32, 37, 48),
    status_fg: rgb(236, 239, 244),
    status_pos_bg: rgb(46, 52, 68),
    status_pos_fg: rgb(255, 190, 130),
    mode_fg: rgb(17, 19, 24),
    mode_normal: rgb(255, 158, 100),
    mode_insert: rgb(158, 206, 106),
    mode_visual: rgb(187, 154, 247),
    mode_command: rgb(224, 175, 104),
    mode_search: rgb(125, 207, 255),
    cmd_bg: rgb(17, 20, 27),
    cmd_fg: rgb(236, 239, 244),
    cmd_info_fg: rgb(169, 177, 214),
    cmd_accent_fg: rgb(255, 158, 100),
    cmd_search_fg: rgb(125, 207, 255),
    error_bg: rgb(190, 45, 65),
    error_fg: rgb(255, 255, 255),
};

// --- Gruvbox -----------------------------------------------------------------

pub const GRUVBOX_DARK: Theme = Theme {
    name: "gruvbox-dark",
    bg: rgb(40, 40, 40),
    fg: rgb(235, 219, 178),
    gutter_bg: rgb(40, 40, 40),
    gutter_fg: rgb(124, 111, 100),
    gutter_current_fg: rgb(250, 189, 47),
    tilde_fg: rgb(102, 92, 84),
    syn_keyword: rgb(251, 73, 52),   // #fb4934 red
    syn_type: rgb(250, 189, 47),     // #fabd2f yellow
    syn_string: rgb(184, 187, 38),   // #b8bb26 green
    syn_number: rgb(211, 134, 155),  // #d3869b purple
    syn_comment: rgb(146, 131, 116), // #928374 gray
    syn_function: rgb(131, 165, 152), // #83a598 blue
    syn_macro: rgb(254, 128, 25),    // #fe8019 orange
    selection_bg: rgb(80, 73, 69),
    selection_fg: rgb(251, 241, 199),
    search_bg: rgb(250, 189, 47),
    search_fg: rgb(40, 40, 40),
    status_bg: rgb(60, 56, 54),
    status_fg: rgb(235, 219, 178),
    status_pos_bg: rgb(80, 73, 69),
    status_pos_fg: rgb(250, 189, 47),
    mode_fg: rgb(40, 40, 40),
    mode_normal: rgb(168, 153, 132),
    mode_insert: rgb(131, 165, 152),
    mode_visual: rgb(254, 128, 25),
    mode_command: rgb(184, 187, 38),
    mode_search: rgb(250, 189, 47),
    cmd_bg: rgb(29, 32, 33),
    cmd_fg: rgb(235, 219, 178),
    cmd_info_fg: rgb(213, 196, 161),
    cmd_accent_fg: rgb(254, 128, 25),
    cmd_search_fg: rgb(250, 189, 47),
    error_bg: rgb(204, 36, 29),
    error_fg: rgb(251, 241, 199),
};

pub const GRUVBOX_HARD: Theme = Theme {
    name: "gruvbox-hard",
    bg: rgb(29, 32, 33),
    gutter_bg: rgb(29, 32, 33),
    cmd_bg: rgb(20, 22, 23),
    ..GRUVBOX_DARK
};

pub const GRUVBOX_SOFT: Theme = Theme {
    name: "gruvbox-soft",
    bg: rgb(50, 48, 47),
    gutter_bg: rgb(50, 48, 47),
    status_bg: rgb(68, 63, 61),
    cmd_bg: rgb(40, 40, 40),
    ..GRUVBOX_DARK
};

pub const GRUVBOX_LIGHT: Theme = Theme {
    name: "gruvbox-light",
    bg: rgb(251, 241, 199),
    fg: rgb(60, 56, 54),
    gutter_bg: rgb(251, 241, 199),
    gutter_fg: rgb(168, 153, 132),
    gutter_current_fg: rgb(175, 58, 3),
    tilde_fg: rgb(189, 174, 147),
    syn_keyword: rgb(157, 0, 6),     // #9d0006
    syn_type: rgb(181, 118, 20),     // #b57614
    syn_string: rgb(121, 116, 14),   // #79740e
    syn_number: rgb(143, 63, 113),   // #8f3f71
    syn_comment: rgb(146, 131, 116), // #928374
    syn_function: rgb(7, 102, 120),  // #076678
    syn_macro: rgb(175, 58, 3),      // #af3a03
    selection_bg: rgb(213, 196, 161),
    selection_fg: rgb(40, 40, 40),
    search_bg: rgb(215, 153, 33),
    search_fg: rgb(251, 241, 199),
    status_bg: rgb(235, 219, 178),
    status_fg: rgb(60, 56, 54),
    status_pos_bg: rgb(213, 196, 161),
    status_pos_fg: rgb(60, 56, 54),
    mode_fg: rgb(251, 241, 199),
    mode_normal: rgb(102, 92, 84),
    mode_insert: rgb(7, 102, 120),
    mode_visual: rgb(175, 58, 3),
    mode_command: rgb(121, 116, 14),
    mode_search: rgb(181, 118, 20),
    cmd_bg: rgb(242, 229, 188),
    cmd_fg: rgb(40, 40, 40),
    cmd_info_fg: rgb(80, 73, 69),
    cmd_accent_fg: rgb(175, 58, 3),
    cmd_search_fg: rgb(7, 102, 120),
    error_bg: rgb(157, 0, 6),
    error_fg: rgb(251, 241, 199),
};

// --- Everforest (Hard / Medium / Soft / Light) -------------------------------

pub const EVERFOREST_MEDIUM: Theme = Theme {
    name: "everforest-medium",
    bg: rgb(45, 53, 59),
    fg: rgb(211, 198, 170),
    gutter_bg: rgb(45, 53, 59),
    gutter_fg: rgb(122, 132, 120),
    gutter_current_fg: rgb(167, 192, 128),
    tilde_fg: rgb(86, 99, 95),
    syn_keyword: rgb(230, 126, 128), // #e67e80 red
    syn_type: rgb(219, 188, 127),    // #dbbc7f yellow
    syn_string: rgb(131, 192, 146),  // #83c092 aqua
    syn_number: rgb(214, 153, 182),  // #d699b6 purple
    syn_comment: rgb(133, 146, 137), // #859289 grey1
    syn_function: rgb(167, 192, 128), // #a7c080 green
    syn_macro: rgb(230, 152, 117),   // #e69875 orange
    selection_bg: rgb(81, 64, 69),
    selection_fg: rgb(211, 198, 170),
    search_bg: rgb(167, 192, 128),
    search_fg: rgb(35, 42, 46),
    status_bg: rgb(52, 63, 68),
    status_fg: rgb(211, 198, 170),
    status_pos_bg: rgb(61, 72, 77),
    status_pos_fg: rgb(167, 192, 128),
    mode_fg: rgb(35, 42, 46),
    mode_normal: rgb(167, 192, 128),
    mode_insert: rgb(127, 187, 179),
    mode_visual: rgb(230, 126, 128),
    mode_command: rgb(219, 188, 127),
    mode_search: rgb(131, 192, 146),
    cmd_bg: rgb(35, 42, 46),
    cmd_fg: rgb(211, 198, 170),
    cmd_info_fg: rgb(157, 169, 160),
    cmd_accent_fg: rgb(230, 152, 117),
    cmd_search_fg: rgb(131, 192, 146),
    error_bg: rgb(230, 126, 128),
    error_fg: rgb(35, 42, 46),
};

pub const EVERFOREST_HARD: Theme = Theme {
    name: "everforest-hard",
    bg: rgb(39, 46, 51),
    gutter_bg: rgb(39, 46, 51),
    status_bg: rgb(46, 56, 60),
    status_pos_bg: rgb(55, 65, 69),
    cmd_bg: rgb(30, 35, 38),
    ..EVERFOREST_MEDIUM
};

pub const EVERFOREST_SOFT: Theme = Theme {
    name: "everforest-soft",
    bg: rgb(51, 60, 67),
    gutter_bg: rgb(51, 60, 67),
    status_bg: rgb(58, 70, 76),
    status_pos_bg: rgb(67, 79, 85),
    cmd_bg: rgb(41, 49, 54),
    ..EVERFOREST_MEDIUM
};

pub const EVERFOREST_LIGHT: Theme = Theme {
    name: "everforest-light",
    bg: rgb(253, 246, 227),
    fg: rgb(92, 106, 114),
    gutter_bg: rgb(253, 246, 227),
    gutter_fg: rgb(166, 176, 160),
    gutter_current_fg: rgb(141, 161, 1),
    tilde_fg: rgb(189, 195, 175),
    syn_keyword: rgb(248, 85, 82),   // #f85552
    syn_type: rgb(223, 160, 0),      // #dfa000
    syn_string: rgb(53, 167, 124),   // #35a77c
    syn_number: rgb(223, 105, 186),  // #df69ba
    syn_comment: rgb(147, 159, 145), // #939f91
    syn_function: rgb(141, 161, 1),  // #8da101
    syn_macro: rgb(245, 125, 38),    // #f57d26
    selection_bg: rgb(234, 237, 199),
    selection_fg: rgb(65, 75, 80),
    search_bg: rgb(141, 161, 1),
    search_fg: rgb(253, 246, 227),
    status_bg: rgb(244, 240, 217),
    status_fg: rgb(92, 106, 114),
    status_pos_bg: rgb(230, 226, 204),
    status_pos_fg: rgb(92, 106, 114),
    mode_fg: rgb(253, 246, 227),
    mode_normal: rgb(141, 161, 1),
    mode_insert: rgb(58, 148, 197),
    mode_visual: rgb(248, 85, 82),
    mode_command: rgb(223, 160, 0),
    mode_search: rgb(53, 167, 124),
    cmd_bg: rgb(239, 235, 212),
    cmd_fg: rgb(65, 75, 80),
    cmd_info_fg: rgb(112, 128, 137),
    cmd_accent_fg: rgb(245, 125, 38),
    cmd_search_fg: rgb(53, 167, 124),
    error_bg: rgb(248, 85, 82),
    error_fg: rgb(253, 246, 227),
};

// --- Catppuccin (Mocha / Macchiato / Frappe / Latte) -------------------------

pub const CATPPUCCIN_MOCHA: Theme = Theme {
    name: "catppuccin-mocha",
    bg: rgb(30, 30, 46),
    fg: rgb(205, 214, 244),
    gutter_bg: rgb(30, 30, 46),
    gutter_fg: rgb(108, 112, 134),
    gutter_current_fg: rgb(180, 190, 254),
    tilde_fg: rgb(69, 71, 90),
    syn_keyword: rgb(203, 166, 247),  // Mauve
    syn_type: rgb(249, 226, 175),     // Yellow
    syn_string: rgb(166, 227, 161),   // Green
    syn_number: rgb(250, 179, 135),   // Peach
    syn_comment: rgb(127, 132, 156),  // Overlay1
    syn_function: rgb(137, 180, 250), // Blue
    syn_macro: rgb(245, 194, 231),    // Pink
    selection_bg: rgb(69, 71, 90),
    selection_fg: rgb(205, 214, 244),
    search_bg: rgb(249, 226, 175),
    search_fg: rgb(17, 17, 27),
    status_bg: rgb(24, 24, 37),
    status_fg: rgb(205, 214, 244),
    status_pos_bg: rgb(49, 50, 68),
    status_pos_fg: rgb(180, 190, 254),
    mode_fg: rgb(17, 17, 27),
    mode_normal: rgb(137, 180, 250),
    mode_insert: rgb(166, 227, 161),
    mode_visual: rgb(203, 166, 247),
    mode_command: rgb(250, 179, 135),
    mode_search: rgb(148, 226, 213),
    cmd_bg: rgb(17, 17, 27),
    cmd_fg: rgb(205, 214, 244),
    cmd_info_fg: rgb(166, 173, 200),
    cmd_accent_fg: rgb(250, 179, 135),
    cmd_search_fg: rgb(148, 226, 213),
    error_bg: rgb(243, 139, 168),
    error_fg: rgb(17, 17, 27),
};

pub const CATPPUCCIN_MACCHIATO: Theme = Theme {
    name: "catppuccin-macchiato",
    bg: rgb(36, 39, 58),
    fg: rgb(202, 211, 245),
    gutter_bg: rgb(36, 39, 58),
    gutter_fg: rgb(110, 115, 141),
    gutter_current_fg: rgb(183, 189, 248),
    tilde_fg: rgb(73, 77, 100),
    syn_keyword: rgb(198, 160, 246),
    syn_type: rgb(238, 212, 159),
    syn_string: rgb(166, 218, 149),
    syn_number: rgb(245, 169, 127),
    syn_comment: rgb(128, 135, 162),
    syn_function: rgb(138, 173, 244),
    syn_macro: rgb(245, 189, 230),
    selection_bg: rgb(73, 77, 100),
    selection_fg: rgb(202, 211, 245),
    search_bg: rgb(238, 212, 159),
    search_fg: rgb(24, 25, 38),
    status_bg: rgb(30, 32, 48),
    status_fg: rgb(202, 211, 245),
    status_pos_bg: rgb(54, 58, 79),
    status_pos_fg: rgb(183, 189, 248),
    mode_fg: rgb(24, 25, 38),
    mode_normal: rgb(138, 173, 244),
    mode_insert: rgb(166, 218, 149),
    mode_visual: rgb(198, 160, 246),
    mode_command: rgb(245, 169, 127),
    mode_search: rgb(139, 213, 202),
    cmd_bg: rgb(24, 25, 38),
    cmd_fg: rgb(202, 211, 245),
    cmd_info_fg: rgb(165, 173, 203),
    cmd_accent_fg: rgb(245, 169, 127),
    cmd_search_fg: rgb(139, 213, 202),
    error_bg: rgb(237, 135, 150),
    error_fg: rgb(24, 25, 38),
};

pub const CATPPUCCIN_FRAPPE: Theme = Theme {
    name: "catppuccin-frappe",
    bg: rgb(48, 52, 70),
    fg: rgb(198, 208, 245),
    gutter_bg: rgb(48, 52, 70),
    gutter_fg: rgb(115, 121, 148),
    gutter_current_fg: rgb(186, 187, 241),
    tilde_fg: rgb(81, 87, 109),
    syn_keyword: rgb(202, 158, 230),
    syn_type: rgb(229, 200, 144),
    syn_string: rgb(166, 209, 137),
    syn_number: rgb(239, 159, 118),
    syn_comment: rgb(131, 139, 167),
    syn_function: rgb(140, 170, 238),
    syn_macro: rgb(244, 184, 228),
    selection_bg: rgb(81, 87, 109),
    selection_fg: rgb(198, 208, 245),
    search_bg: rgb(229, 200, 144),
    search_fg: rgb(35, 38, 52),
    status_bg: rgb(41, 44, 60),
    status_fg: rgb(198, 208, 245),
    status_pos_bg: rgb(65, 69, 89),
    status_pos_fg: rgb(186, 187, 241),
    mode_fg: rgb(35, 38, 52),
    mode_normal: rgb(140, 170, 238),
    mode_insert: rgb(166, 209, 137),
    mode_visual: rgb(202, 158, 230),
    mode_command: rgb(239, 159, 118),
    mode_search: rgb(129, 200, 190),
    cmd_bg: rgb(35, 38, 52),
    cmd_fg: rgb(198, 208, 245),
    cmd_info_fg: rgb(165, 173, 206),
    cmd_accent_fg: rgb(239, 159, 118),
    cmd_search_fg: rgb(129, 200, 190),
    error_bg: rgb(231, 130, 132),
    error_fg: rgb(35, 38, 52),
};

pub const CATPPUCCIN_LATTE: Theme = Theme {
    name: "catppuccin-latte",
    bg: rgb(239, 241, 245),
    fg: rgb(76, 79, 105),
    gutter_bg: rgb(239, 241, 245),
    gutter_fg: rgb(156, 160, 176),
    gutter_current_fg: rgb(114, 135, 253),
    tilde_fg: rgb(188, 192, 204),
    syn_keyword: rgb(136, 57, 239),  // Mauve
    syn_type: rgb(223, 142, 29),     // Yellow
    syn_string: rgb(64, 160, 43),    // Green
    syn_number: rgb(254, 100, 11),   // Peach
    syn_comment: rgb(140, 143, 161), // Overlay1
    syn_function: rgb(30, 102, 245), // Blue
    syn_macro: rgb(234, 118, 203),   // Pink
    selection_bg: rgb(204, 208, 218),
    selection_fg: rgb(76, 79, 105),
    search_bg: rgb(223, 142, 29),
    search_fg: rgb(239, 241, 245),
    status_bg: rgb(230, 233, 239),
    status_fg: rgb(76, 79, 105),
    status_pos_bg: rgb(204, 208, 218),
    status_pos_fg: rgb(76, 79, 105),
    mode_fg: rgb(239, 241, 245),
    mode_normal: rgb(30, 102, 245),
    mode_insert: rgb(64, 160, 43),
    mode_visual: rgb(136, 57, 239),
    mode_command: rgb(254, 100, 11),
    mode_search: rgb(23, 146, 153),
    cmd_bg: rgb(220, 224, 232),
    cmd_fg: rgb(76, 79, 105),
    cmd_info_fg: rgb(108, 111, 133),
    cmd_accent_fg: rgb(254, 100, 11),
    cmd_search_fg: rgb(23, 146, 153),
    error_bg: rgb(210, 15, 57),
    error_fg: rgb(239, 241, 245),
};

// --- Kanagawa (Wave / Dragon / Lotus) ----------------------------------------

pub const KANAGAWA_WAVE: Theme = Theme {
    name: "kanagawa-wave",
    bg: rgb(31, 31, 40),           // #1f1f28 sumiInk3
    fg: rgb(220, 215, 186),        // #dcd7ba fujiWhite
    gutter_bg: rgb(31, 31, 40),
    gutter_fg: rgb(84, 84, 109),   // #54546d sumiInk6
    gutter_current_fg: rgb(255, 158, 59), // #ff9e3b roninYellow
    tilde_fg: rgb(54, 54, 70),
    syn_keyword: rgb(149, 127, 184),  // #957fb8 oniViolet
    syn_type: rgb(122, 168, 159),     // #7aa89f waveAqua2
    syn_string: rgb(152, 187, 108),   // #98bb6c springGreen
    syn_number: rgb(210, 126, 153),   // #d27e99 sakuraPink
    syn_comment: rgb(114, 113, 105),  // #727169 fujiGray
    syn_function: rgb(126, 156, 216), // #7e9cd8 crystalBlue
    syn_macro: rgb(255, 160, 102),    // #ffa066 surimiOrange
    selection_bg: rgb(45, 79, 103),   // #2d4f67 waveBlue2
    selection_fg: rgb(220, 215, 186),
    search_bg: rgb(255, 158, 59),
    search_fg: rgb(22, 22, 29),
    status_bg: rgb(22, 22, 29),       // #16161d sumiInk0
    status_fg: rgb(220, 215, 186),
    status_pos_bg: rgb(42, 42, 55),
    status_pos_fg: rgb(230, 195, 132), // #e6c384 carpYellow
    mode_fg: rgb(22, 22, 29),
    mode_normal: rgb(126, 156, 216),
    mode_insert: rgb(152, 187, 108),
    mode_visual: rgb(149, 127, 184),
    mode_command: rgb(230, 195, 132),
    mode_search: rgb(122, 168, 159),
    cmd_bg: rgb(22, 22, 29),
    cmd_fg: rgb(220, 215, 186),
    cmd_info_fg: rgb(200, 192, 147),
    cmd_accent_fg: rgb(255, 160, 102),
    cmd_search_fg: rgb(122, 168, 159),
    error_bg: rgb(195, 64, 67),       // #c34043 autumnRed
    error_fg: rgb(220, 215, 186),
};

pub const KANAGAWA_DRAGON: Theme = Theme {
    name: "kanagawa-dragon",
    bg: rgb(24, 22, 22),           // #181616 dragonBlack3
    fg: rgb(197, 201, 197),        // #c5c9c5 dragonWhite
    gutter_bg: rgb(24, 22, 22),
    gutter_fg: rgb(98, 94, 90),    // #625e5a dragonBlack6
    gutter_current_fg: rgb(196, 178, 138), // #c4b28a dragonYellow
    tilde_fg: rgb(57, 56, 54),     // #393836 dragonBlack5
    syn_keyword: rgb(137, 146, 167),  // #8992a7 dragonViolet
    syn_type: rgb(142, 164, 162),     // #8ea4a2 dragonAqua
    syn_string: rgb(138, 154, 123),   // #8a9a7b dragonGreen2
    syn_number: rgb(162, 146, 163),   // #a292a3 dragonPink
    syn_comment: rgb(115, 124, 115),  // #737c73 dragonAsh
    syn_function: rgb(139, 164, 176), // #8ba4b0 dragonBlue2
    syn_macro: rgb(182, 146, 123),    // #b6927b dragonOrange
    selection_bg: rgb(45, 79, 103),
    selection_fg: rgb(197, 201, 197),
    search_bg: rgb(196, 178, 138),
    search_fg: rgb(13, 12, 12),
    status_bg: rgb(13, 12, 12),       // #0d0c0c dragonBlack0
    status_fg: rgb(197, 201, 197),
    status_pos_bg: rgb(40, 39, 39),   // #282727 dragonBlack4
    status_pos_fg: rgb(196, 178, 138),
    mode_fg: rgb(13, 12, 12),
    mode_normal: rgb(139, 164, 176),
    mode_insert: rgb(138, 154, 123),
    mode_visual: rgb(162, 146, 163),
    mode_command: rgb(196, 178, 138),
    mode_search: rgb(142, 164, 162),
    cmd_bg: rgb(13, 12, 12),
    cmd_fg: rgb(197, 201, 197),
    cmd_info_fg: rgb(166, 166, 156),  // #a6a69c dragonGray
    cmd_accent_fg: rgb(182, 146, 123),
    cmd_search_fg: rgb(142, 164, 162),
    error_bg: rgb(196, 116, 110),     // #c4746e dragonRed
    error_fg: rgb(13, 12, 12),
};

pub const KANAGAWA_LOTUS: Theme = Theme {
    name: "kanagawa-lotus",
    bg: rgb(242, 236, 188),        // #f2ecbc lotusWhite3
    fg: rgb(84, 84, 100),          // #545464 lotusInk1
    gutter_bg: rgb(242, 236, 188),
    gutter_fg: rgb(138, 137, 128), // #8a8980 lotusGray3
    gutter_current_fg: rgb(204, 109, 0), // #cc6d00 lotusOrange
    tilde_fg: rgb(181, 203, 208),
    syn_keyword: rgb(98, 76, 131),   // #624c83 lotusViolet4
    syn_type: rgb(89, 123, 117),     // #597b75 lotusAqua
    syn_string: rgb(111, 137, 78),   // #6f894e lotusGreen
    syn_number: rgb(179, 91, 121),   // #b35b79 lotusPink
    syn_comment: rgb(138, 137, 128), // #8a8980 lotusGray3
    syn_function: rgb(77, 105, 155), // #4d699b lotusBlue4
    syn_macro: rgb(204, 109, 0),     // #cc6d00 lotusOrange
    selection_bg: rgb(199, 215, 224), // #c7d7e0 lotusBlue1
    selection_fg: rgb(67, 67, 108),  // #43436c lotusInk2
    search_bg: rgb(222, 152, 0),     // #de9800 lotusYellow3
    search_fg: rgb(242, 236, 188),
    status_bg: rgb(229, 221, 176),   // #e5ddb0 lotusWhite1
    status_fg: rgb(84, 84, 100),
    status_pos_bg: rgb(213, 206, 163), // #d5cea3 lotusWhite0
    status_pos_fg: rgb(67, 67, 108),
    mode_fg: rgb(242, 236, 188),
    mode_normal: rgb(77, 105, 155),
    mode_insert: rgb(111, 137, 78),
    mode_visual: rgb(98, 76, 131),
    mode_command: rgb(204, 109, 0),
    mode_search: rgb(89, 123, 117),
    cmd_bg: rgb(213, 206, 163),
    cmd_fg: rgb(67, 67, 108),
    cmd_info_fg: rgb(113, 110, 97),
    cmd_accent_fg: rgb(204, 109, 0),
    cmd_search_fg: rgb(89, 123, 117),
    error_bg: rgb(200, 64, 83),      // #c84053 lotusRed
    error_fg: rgb(242, 236, 188),
};

// --- Bonus Classics: TokyoNight, Dracula, Nord -------------------------------

pub const TOKYONIGHT: Theme = Theme {
    name: "tokyonight",
    bg: rgb(26, 27, 38),
    fg: rgb(192, 202, 245),
    gutter_bg: rgb(26, 27, 38),
    gutter_fg: rgb(86, 95, 137),
    gutter_current_fg: rgb(255, 158, 100),
    tilde_fg: rgb(59, 66, 97),
    syn_keyword: rgb(187, 154, 247),
    syn_type: rgb(42, 195, 222),
    syn_string: rgb(158, 206, 106),
    syn_number: rgb(255, 158, 100),
    syn_comment: rgb(86, 95, 137),
    syn_function: rgb(122, 162, 247),
    syn_macro: rgb(125, 207, 255),
    selection_bg: rgb(51, 70, 124),
    selection_fg: rgb(192, 202, 245),
    search_bg: rgb(224, 175, 104),
    search_fg: rgb(21, 22, 30),
    status_bg: rgb(22, 22, 30),
    status_fg: rgb(192, 202, 245),
    status_pos_bg: rgb(41, 46, 66),
    status_pos_fg: rgb(122, 162, 247),
    mode_fg: rgb(21, 22, 30),
    mode_normal: rgb(122, 162, 247),
    mode_insert: rgb(158, 206, 106),
    mode_visual: rgb(187, 154, 247),
    mode_command: rgb(224, 175, 104),
    mode_search: rgb(125, 207, 255),
    cmd_bg: rgb(21, 22, 30),
    cmd_fg: rgb(192, 202, 245),
    cmd_info_fg: rgb(169, 177, 214),
    cmd_accent_fg: rgb(255, 158, 100),
    cmd_search_fg: rgb(125, 207, 255),
    error_bg: rgb(247, 118, 142),
    error_fg: rgb(21, 22, 30),
};

pub const DRACULA: Theme = Theme {
    name: "dracula",
    bg: rgb(40, 42, 54),
    fg: rgb(248, 248, 242),
    gutter_bg: rgb(40, 42, 54),
    gutter_fg: rgb(98, 114, 164),
    gutter_current_fg: rgb(241, 250, 140),
    tilde_fg: rgb(68, 71, 90),
    syn_keyword: rgb(255, 121, 198),  // Pink
    syn_type: rgb(139, 233, 253),     // Cyan
    syn_string: rgb(241, 250, 140),   // Yellow
    syn_number: rgb(189, 147, 249),   // Purple
    syn_comment: rgb(98, 114, 164),   // Comment
    syn_function: rgb(80, 250, 123),  // Green
    syn_macro: rgb(255, 184, 108),    // Orange
    selection_bg: rgb(68, 71, 90),
    selection_fg: rgb(248, 248, 242),
    search_bg: rgb(241, 250, 140),
    search_fg: rgb(40, 42, 54),
    status_bg: rgb(33, 34, 44),
    status_fg: rgb(248, 248, 242),
    status_pos_bg: rgb(68, 71, 90),
    status_pos_fg: rgb(189, 147, 249),
    mode_fg: rgb(40, 42, 54),
    mode_normal: rgb(189, 147, 249),
    mode_insert: rgb(80, 250, 123),
    mode_visual: rgb(255, 121, 198),
    mode_command: rgb(255, 184, 108),
    mode_search: rgb(139, 233, 253),
    cmd_bg: rgb(25, 26, 33),
    cmd_fg: rgb(248, 248, 242),
    cmd_info_fg: rgb(191, 191, 191),
    cmd_accent_fg: rgb(255, 121, 198),
    cmd_search_fg: rgb(139, 233, 253),
    error_bg: rgb(255, 85, 85),
    error_fg: rgb(248, 248, 242),
};

pub const NORD: Theme = Theme {
    name: "nord",
    bg: rgb(46, 52, 64),
    fg: rgb(236, 239, 244),
    gutter_bg: rgb(46, 52, 64),
    gutter_fg: rgb(97, 110, 136),
    gutter_current_fg: rgb(136, 192, 208),
    tilde_fg: rgb(76, 86, 106),
    syn_keyword: rgb(129, 161, 193),  // Nord9
    syn_type: rgb(143, 188, 187),     // Nord7
    syn_string: rgb(163, 190, 140),   // Nord14
    syn_number: rgb(180, 142, 173),   // Nord15
    syn_comment: rgb(97, 110, 136),   // Nord3+
    syn_function: rgb(136, 192, 208), // Nord8
    syn_macro: rgb(208, 135, 112),    // Nord12
    selection_bg: rgb(67, 76, 94),
    selection_fg: rgb(236, 239, 244),
    search_bg: rgb(235, 203, 139),
    search_fg: rgb(46, 52, 64),
    status_bg: rgb(59, 66, 82),
    status_fg: rgb(236, 239, 244),
    status_pos_bg: rgb(67, 76, 94),
    status_pos_fg: rgb(136, 192, 208),
    mode_fg: rgb(46, 52, 64),
    mode_normal: rgb(136, 192, 208),
    mode_insert: rgb(163, 190, 140),
    mode_visual: rgb(180, 142, 173),
    mode_command: rgb(235, 203, 139),
    mode_search: rgb(129, 161, 193),
    cmd_bg: rgb(36, 41, 51),
    cmd_fg: rgb(236, 239, 244),
    cmd_info_fg: rgb(216, 222, 233),
    cmd_accent_fg: rgb(136, 192, 208),
    cmd_search_fg: rgb(129, 161, 193),
    error_bg: rgb(191, 97, 106),
    error_fg: rgb(236, 239, 244),
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_aliases_spaces_and_kanagawa_variants() {
        assert_eq!(Theme::by_name("gruvbox").unwrap().name, "gruvbox-dark");
        assert_eq!(Theme::by_name("everforest hard").unwrap().name, "everforest-hard");
        assert_eq!(Theme::by_name("catppucin machiato").unwrap().name, "catppuccin-macchiato");
        assert_eq!(Theme::by_name("kanagawa").unwrap().name, "kanagawa-wave");
        assert_eq!(Theme::by_name("kanagawa wave").unwrap().name, "kanagawa-wave");
        assert_eq!(Theme::by_name("kanagawa dragon").unwrap().name, "kanagawa-dragon");
        assert_eq!(Theme::by_name("kanagawa lotus").unwrap().name, "kanagawa-lotus");
        assert!(Theme::by_name("nonexistent-theme").is_none());
    }

    #[test]
    fn cycles_next_and_prev() {
        let first = ALL_THEMES[0];
        assert_eq!(first.next().name, ALL_THEMES[1].name);
        assert_eq!(first.prev().name, ALL_THEMES.last().unwrap().name);
    }
}
