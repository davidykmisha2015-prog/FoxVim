use crossterm::style::Color;

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::Rgb { r, g, b }
}

#[allow(dead_code)]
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
    TOKYONIGHT,
    DRACULA,
    NORD,
    KANAGAWA,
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

    pub fn by_name(raw: &str) -> Option<Theme> {
        // Normalize spaces/underscores to hyphens and lowercase
        let normalized: String = raw
            .trim()
            .to_lowercase()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join("-")
            .replace('_', "-");

        // Handle short aliases and common typos gracefully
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
            "tokyonight" | "tokyo-night" | "tokyo" => "tokyonight",
            "dracula" => "dracula",
            "nord" => "nord",
            "kanagawa" => "kanagawa",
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
// Built-in Colorschemes (authentic TrueColor palettes)
// =============================================================================

pub const FOXVIM: Theme = Theme {
    name: "foxvim",
    bg: rgb(22, 25, 33),
    fg: rgb(226, 232, 240),
    gutter_bg: rgb(22, 25, 33),
    gutter_fg: rgb(88, 97, 118),
    gutter_current_fg: rgb(255, 158, 100),
    tilde_fg: rgb(65, 72, 92),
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
    bg: rgb(40, 40, 40),           // #282828
    fg: rgb(235, 219, 178),        // #ebdbb2
    gutter_bg: rgb(40, 40, 40),
    gutter_fg: rgb(124, 111, 100), // #7c6f64
    gutter_current_fg: rgb(250, 189, 47), // #fabd2f
    tilde_fg: rgb(102, 92, 84),    // #665c54
    selection_bg: rgb(80, 73, 69), // #504945
    selection_fg: rgb(251, 241, 199),
    search_bg: rgb(250, 189, 47),  // #fabd2f
    search_fg: rgb(40, 40, 40),
    status_bg: rgb(60, 56, 54),    // #3c3836
    status_fg: rgb(235, 219, 178),
    status_pos_bg: rgb(80, 73, 69),
    status_pos_fg: rgb(250, 189, 47),
    mode_fg: rgb(40, 40, 40),
    mode_normal: rgb(168, 153, 132), // #a89984
    mode_insert: rgb(131, 165, 152), // #83a598
    mode_visual: rgb(254, 128, 25),  // #fe8019
    mode_command: rgb(184, 187, 38), // #b8bb26
    mode_search: rgb(250, 189, 47),  // #fabd2f
    cmd_bg: rgb(29, 32, 33),         // #1d2021
    cmd_fg: rgb(235, 219, 178),
    cmd_info_fg: rgb(213, 196, 161), // #d5c4a1
    cmd_accent_fg: rgb(254, 128, 25),
    cmd_search_fg: rgb(250, 189, 47),
    error_bg: rgb(204, 36, 29),      // #cc241d
    error_fg: rgb(251, 241, 199),
};

pub const GRUVBOX_HARD: Theme = Theme {
    name: "gruvbox-hard",
    bg: rgb(29, 32, 33), // #1d2021
    gutter_bg: rgb(29, 32, 33),
    cmd_bg: rgb(20, 22, 23),
    ..GRUVBOX_DARK
};

pub const GRUVBOX_SOFT: Theme = Theme {
    name: "gruvbox-soft",
    bg: rgb(50, 48, 47), // #32302f
    gutter_bg: rgb(50, 48, 47),
    status_bg: rgb(68, 63, 61),
    cmd_bg: rgb(40, 40, 40),
    ..GRUVBOX_DARK
};

pub const GRUVBOX_LIGHT: Theme = Theme {
    name: "gruvbox-light",
    bg: rgb(251, 241, 199),        // #fbf1c7
    fg: rgb(60, 56, 54),           // #3c3836
    gutter_bg: rgb(251, 241, 199),
    gutter_fg: rgb(168, 153, 132), // #a89984
    gutter_current_fg: rgb(175, 58, 3), // #af3a03
    tilde_fg: rgb(189, 174, 147),
    selection_bg: rgb(213, 196, 161), // #d5c4a1
    selection_fg: rgb(40, 40, 40),
    search_bg: rgb(215, 153, 33),  // #d79921
    search_fg: rgb(251, 241, 199),
    status_bg: rgb(235, 219, 178), // #ebdbb2
    status_fg: rgb(60, 56, 54),
    status_pos_bg: rgb(213, 196, 161),
    status_pos_fg: rgb(60, 56, 54),
    mode_fg: rgb(251, 241, 199),
    mode_normal: rgb(102, 92, 84),   // #665c54
    mode_insert: rgb(7, 102, 120),   // #076678
    mode_visual: rgb(175, 58, 3),    // #af3a03
    mode_command: rgb(121, 116, 14), // #79740e
    mode_search: rgb(181, 118, 20),  // #b57614
    cmd_bg: rgb(242, 229, 188),      // #f2e5bc
    cmd_fg: rgb(40, 40, 40),
    cmd_info_fg: rgb(80, 73, 69),
    cmd_accent_fg: rgb(175, 58, 3),
    cmd_search_fg: rgb(7, 102, 120),
    error_bg: rgb(157, 0, 6),        // #9d0006
    error_fg: rgb(251, 241, 199),
};

// --- Everforest (Hard / Medium / Soft / Light) -------------------------------

pub const EVERFOREST_MEDIUM: Theme = Theme {
    name: "everforest-medium",
    bg: rgb(45, 53, 59),           // #2d353b
    fg: rgb(211, 198, 170),        // #d3c6aa
    gutter_bg: rgb(45, 53, 59),
    gutter_fg: rgb(122, 132, 120), // #7a8478
    gutter_current_fg: rgb(167, 192, 128), // #a7c080
    tilde_fg: rgb(86, 99, 95),     // #56635f
    selection_bg: rgb(81, 64, 69), // #514045 (official Everforest visual bg)
    selection_fg: rgb(211, 198, 170),
    search_bg: rgb(167, 192, 128), // #a7c080
    search_fg: rgb(35, 42, 46),
    status_bg: rgb(52, 63, 68),    // #343f44
    status_fg: rgb(211, 198, 170),
    status_pos_bg: rgb(61, 72, 77), // #3d484d
    status_pos_fg: rgb(167, 192, 128),
    mode_fg: rgb(35, 42, 46),
    mode_normal: rgb(167, 192, 128),  // #a7c080 green
    mode_insert: rgb(127, 187, 179),  // #7fbbb3 blue
    mode_visual: rgb(230, 126, 128),  // #e67e80 red
    mode_command: rgb(219, 188, 127), // #dbbc7f yellow
    mode_search: rgb(131, 192, 146),  // #83c092 aqua
    cmd_bg: rgb(35, 42, 46),          // #232a2e
    cmd_fg: rgb(211, 198, 170),
    cmd_info_fg: rgb(157, 169, 160),  // #9da9a0
    cmd_accent_fg: rgb(230, 152, 117), // #e69875 orange
    cmd_search_fg: rgb(131, 192, 146),
    error_bg: rgb(230, 126, 128),
    error_fg: rgb(35, 42, 46),
};

pub const EVERFOREST_HARD: Theme = Theme {
    name: "everforest-hard",
    bg: rgb(39, 46, 51),        // #272e33
    gutter_bg: rgb(39, 46, 51),
    status_bg: rgb(46, 56, 60), // #2e383c
    status_pos_bg: rgb(55, 65, 69),
    cmd_bg: rgb(30, 35, 38),    // #1e2326
    ..EVERFOREST_MEDIUM
};

pub const EVERFOREST_SOFT: Theme = Theme {
    name: "everforest-soft",
    bg: rgb(51, 60, 67),        // #333c43
    gutter_bg: rgb(51, 60, 67),
    status_bg: rgb(58, 70, 76), // #3a464c
    status_pos_bg: rgb(67, 79, 85),
    cmd_bg: rgb(41, 49, 54),    // #293136
    ..EVERFOREST_MEDIUM
};

pub const EVERFOREST_LIGHT: Theme = Theme {
    name: "everforest-light",
    bg: rgb(253, 246, 227),         // #fdf6e3
    fg: rgb(92, 106, 114),          // #5c6a72
    gutter_bg: rgb(253, 246, 227),
    gutter_fg: rgb(166, 176, 160),  // #a6b0a0
    gutter_current_fg: rgb(141, 161, 1), // #8da101
    tilde_fg: rgb(189, 195, 175),
    selection_bg: rgb(234, 237, 199), // #eaedc7
    selection_fg: rgb(65, 75, 80),
    search_bg: rgb(141, 161, 1),
    search_fg: rgb(253, 246, 227),
    status_bg: rgb(244, 240, 217),  // #f4f0d9
    status_fg: rgb(92, 106, 114),
    status_pos_bg: rgb(230, 226, 204),
    status_pos_fg: rgb(92, 106, 114),
    mode_fg: rgb(253, 246, 227),
    mode_normal: rgb(141, 161, 1),  // #8da101
    mode_insert: rgb(58, 148, 197), // #3a94c5
    mode_visual: rgb(248, 85, 82),  // #f85552
    mode_command: rgb(223, 160, 0), // #dfa000
    mode_search: rgb(53, 167, 124), // #35a77c
    cmd_bg: rgb(239, 235, 212),     // #efebd4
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
    bg: rgb(30, 30, 46),           // #1e1e2e Base
    fg: rgb(205, 214, 244),        // #cdd6f4 Text
    gutter_bg: rgb(30, 30, 46),
    gutter_fg: rgb(108, 112, 134), // #6c7086 Overlay0
    gutter_current_fg: rgb(180, 190, 254), // #b4befe Lavender
    tilde_fg: rgb(69, 71, 90),     // #45475a Surface1
    selection_bg: rgb(69, 71, 90), // #45475a Surface1
    selection_fg: rgb(205, 214, 244),
    search_bg: rgb(249, 226, 175), // #f9e2af Yellow
    search_fg: rgb(17, 17, 27),    // #11111b Crust
    status_bg: rgb(24, 24, 37),    // #181825 Mantle
    status_fg: rgb(205, 214, 244),
    status_pos_bg: rgb(49, 50, 68), // #313244 Surface0
    status_pos_fg: rgb(180, 190, 254),
    mode_fg: rgb(17, 17, 27),
    mode_normal: rgb(137, 180, 250),  // #89b4fa Blue
    mode_insert: rgb(166, 227, 161),  // #a6e3a1 Green
    mode_visual: rgb(203, 166, 247),  // #cba6f7 Mauve
    mode_command: rgb(250, 179, 135), // #fab387 Peach
    mode_search: rgb(148, 226, 213),  // #94e2d5 Teal
    cmd_bg: rgb(17, 17, 27),          // #11111b Crust
    cmd_fg: rgb(205, 214, 244),
    cmd_info_fg: rgb(166, 173, 200),  // #a6adc8 Subtext0
    cmd_accent_fg: rgb(250, 179, 135),
    cmd_search_fg: rgb(148, 226, 213),
    error_bg: rgb(243, 139, 168),     // #f38ba8 Red
    error_fg: rgb(17, 17, 27),
};

pub const CATPPUCCIN_MACCHIATO: Theme = Theme {
    name: "catppuccin-macchiato",
    bg: rgb(36, 39, 58),           // #24273a Base
    fg: rgb(202, 211, 245),        // #cad3f5 Text
    gutter_bg: rgb(36, 39, 58),
    gutter_fg: rgb(110, 115, 141), // #6e738d Overlay0
    gutter_current_fg: rgb(183, 189, 248), // #b7bdf8 Lavender
    tilde_fg: rgb(73, 77, 100),    // #494d64 Surface1
    selection_bg: rgb(73, 77, 100),
    selection_fg: rgb(202, 211, 245),
    search_bg: rgb(238, 212, 159), // #eed49f Yellow
    search_fg: rgb(24, 25, 38),    // #181926 Crust
    status_bg: rgb(30, 32, 48),    // #1e2030 Mantle
    status_fg: rgb(202, 211, 245),
    status_pos_bg: rgb(54, 58, 79), // #363a4f Surface0
    status_pos_fg: rgb(183, 189, 248),
    mode_fg: rgb(24, 25, 38),
    mode_normal: rgb(138, 173, 244),  // #8aadf4 Blue
    mode_insert: rgb(166, 218, 149),  // #a6da95 Green
    mode_visual: rgb(198, 160, 246),  // #c6a0f6 Mauve
    mode_command: rgb(245, 169, 127), // #f5a97f Peach
    mode_search: rgb(139, 213, 202),  // #8bd5ca Teal
    cmd_bg: rgb(24, 25, 38),          // #181926 Crust
    cmd_fg: rgb(202, 211, 245),
    cmd_info_fg: rgb(165, 173, 203),  // #a5adcb Subtext0
    cmd_accent_fg: rgb(245, 169, 127),
    cmd_search_fg: rgb(139, 213, 202),
    error_bg: rgb(237, 135, 150),     // #ed8796 Red
    error_fg: rgb(24, 25, 38),
};

pub const CATPPUCCIN_FRAPPE: Theme = Theme {
    name: "catppuccin-frappe",
    bg: rgb(48, 52, 70),           // #303446 Base
    fg: rgb(198, 208, 245),        // #c6d0f5 Text
    gutter_bg: rgb(48, 52, 70),
    gutter_fg: rgb(115, 121, 148), // #737994 Overlay0
    gutter_current_fg: rgb(186, 187, 241), // #babbf1 Lavender
    tilde_fg: rgb(81, 87, 109),    // #51576d Surface1
    selection_bg: rgb(81, 87, 109),
    selection_fg: rgb(198, 208, 245),
    search_bg: rgb(229, 200, 144), // #e5c890 Yellow
    search_fg: rgb(35, 38, 52),    // #232634 Crust
    status_bg: rgb(41, 44, 60),    // #292c3c Mantle
    status_fg: rgb(198, 208, 245),
    status_pos_bg: rgb(65, 69, 89), // #414559 Surface0
    status_pos_fg: rgb(186, 187, 241),
    mode_fg: rgb(35, 38, 52),
    mode_normal: rgb(140, 170, 238),  // #8caaee Blue
    mode_insert: rgb(166, 209, 137),  // #a6d189 Green
    mode_visual: rgb(202, 158, 230),  // #ca9ee6 Mauve
    mode_command: rgb(239, 159, 118), // #ef9f76 Peach
    mode_search: rgb(129, 200, 190),  // #81c8be Teal
    cmd_bg: rgb(35, 38, 52),          // #232634 Crust
    cmd_fg: rgb(198, 208, 245),
    cmd_info_fg: rgb(165, 173, 206),
    cmd_accent_fg: rgb(239, 159, 118),
    cmd_search_fg: rgb(129, 200, 190),
    error_bg: rgb(231, 130, 132),     // #e78284 Red
    error_fg: rgb(35, 38, 52),
};

pub const CATPPUCCIN_LATTE: Theme = Theme {
    name: "catppuccin-latte",
    bg: rgb(239, 241, 245),        // #eff1f5 Base
    fg: rgb(76, 79, 105),          // #4c4f69 Text
    gutter_bg: rgb(239, 241, 245),
    gutter_fg: rgb(156, 160, 176), // #9ca0b0 Overlay0
    gutter_current_fg: rgb(114, 135, 253), // #7287fd Lavender
    tilde_fg: rgb(188, 192, 204),  // #bcc0cc Surface1
    selection_bg: rgb(204, 208, 218), // #ccd0da Surface0
    selection_fg: rgb(76, 79, 105),
    search_bg: rgb(223, 142, 29),  // #df8e1d Yellow
    search_fg: rgb(239, 241, 245),
    status_bg: rgb(230, 233, 239), // #e6e9ef Mantle
    status_fg: rgb(76, 79, 105),
    status_pos_bg: rgb(204, 208, 218),
    status_pos_fg: rgb(76, 79, 105),
    mode_fg: rgb(239, 241, 245),
    mode_normal: rgb(30, 102, 245),  // #1e66f5 Blue
    mode_insert: rgb(64, 160, 43),   // #40a02b Green
    mode_visual: rgb(136, 57, 239),  // #8839ef Mauve
    mode_command: rgb(254, 100, 11), // #fe640b Peach
    mode_search: rgb(23, 146, 153),  // #179299 Teal
    cmd_bg: rgb(220, 224, 232),      // #dce0e8 Crust
    cmd_fg: rgb(76, 79, 105),
    cmd_info_fg: rgb(108, 111, 133),
    cmd_accent_fg: rgb(254, 100, 11),
    cmd_search_fg: rgb(23, 146, 153),
    error_bg: rgb(210, 15, 57),      // #d20f39 Red
    error_fg: rgb(239, 241, 245),
};

// --- Bonus Classics: TokyoNight, Dracula, Nord, Kanagawa ---------------------

pub const TOKYONIGHT: Theme = Theme {
    name: "tokyonight",
    bg: rgb(26, 27, 38),           // #1a1b26
    fg: rgb(192, 202, 245),        // #c0caf5
    gutter_bg: rgb(26, 27, 38),
    gutter_fg: rgb(86, 95, 137),   // #565f89
    gutter_current_fg: rgb(255, 158, 100),
    tilde_fg: rgb(59, 66, 97),
    selection_bg: rgb(51, 70, 124), // #33467c
    selection_fg: rgb(192, 202, 245),
    search_bg: rgb(224, 175, 104), // #e0af68
    search_fg: rgb(21, 22, 30),
    status_bg: rgb(22, 22, 30),    // #16161e
    status_fg: rgb(192, 202, 245),
    status_pos_bg: rgb(41, 46, 66),
    status_pos_fg: rgb(122, 162, 247),
    mode_fg: rgb(21, 22, 30),
    mode_normal: rgb(122, 162, 247), // #7aa2f7
    mode_insert: rgb(158, 206, 106), // #9ece6a
    mode_visual: rgb(187, 154, 247), // #bb9af7
    mode_command: rgb(224, 175, 104), // #e0af68
    mode_search: rgb(125, 207, 255), // #7dcfff
    cmd_bg: rgb(21, 22, 30),
    cmd_fg: rgb(192, 202, 245),
    cmd_info_fg: rgb(169, 177, 214),
    cmd_accent_fg: rgb(255, 158, 100),
    cmd_search_fg: rgb(125, 207, 255),
    error_bg: rgb(247, 118, 142),    // #f7768e
    error_fg: rgb(21, 22, 30),
};

pub const DRACULA: Theme = Theme {
    name: "dracula",
    bg: rgb(40, 42, 54),           // #282a36
    fg: rgb(248, 248, 242),        // #f8f8f2
    gutter_bg: rgb(40, 42, 54),
    gutter_fg: rgb(98, 114, 164),  // #6272a4
    gutter_current_fg: rgb(241, 250, 140), // #f1fa8c
    tilde_fg: rgb(68, 71, 90),
    selection_bg: rgb(68, 71, 90), // #44475a
    selection_fg: rgb(248, 248, 242),
    search_bg: rgb(241, 250, 140),
    search_fg: rgb(40, 42, 54),
    status_bg: rgb(33, 34, 44),    // #21222c
    status_fg: rgb(248, 248, 242),
    status_pos_bg: rgb(68, 71, 90),
    status_pos_fg: rgb(189, 147, 249),
    mode_fg: rgb(40, 42, 54),
    mode_normal: rgb(189, 147, 249),  // #bd93f9 Purple
    mode_insert: rgb(80, 250, 123),   // #50fa7b Green
    mode_visual: rgb(255, 121, 198),  // #ff79c6 Pink
    mode_command: rgb(255, 184, 108), // #ffb86c Orange
    mode_search: rgb(139, 233, 253),  // #8be9fd Cyan
    cmd_bg: rgb(25, 26, 33),
    cmd_fg: rgb(248, 248, 242),
    cmd_info_fg: rgb(191, 191, 191),
    cmd_accent_fg: rgb(255, 121, 198),
    cmd_search_fg: rgb(139, 233, 253),
    error_bg: rgb(255, 85, 85),       // #ff5555
    error_fg: rgb(248, 248, 242),
};

pub const NORD: Theme = Theme {
    name: "nord",
    bg: rgb(46, 52, 64),           // #2e3440
    fg: rgb(236, 239, 244),        // #eceff4
    gutter_bg: rgb(46, 52, 64),
    gutter_fg: rgb(97, 110, 136),  // #616e88
    gutter_current_fg: rgb(136, 192, 208), // #88c0d0
    tilde_fg: rgb(76, 86, 106),
    selection_bg: rgb(67, 76, 94), // #434c5e
    selection_fg: rgb(236, 239, 244),
    search_bg: rgb(235, 203, 139), // #ebcb8b
    search_fg: rgb(46, 52, 64),
    status_bg: rgb(59, 66, 82),    // #3b4252
    status_fg: rgb(236, 239, 244),
    status_pos_bg: rgb(67, 76, 94),
    status_pos_fg: rgb(136, 192, 208),
    mode_fg: rgb(46, 52, 64),
    mode_normal: rgb(136, 192, 208),  // #88c0d0
    mode_insert: rgb(163, 190, 140),  // #a3be8c
    mode_visual: rgb(180, 142, 173),  // #b48ead
    mode_command: rgb(235, 203, 139), // #ebcb8b
    mode_search: rgb(129, 161, 193),  // #81a1c1
    cmd_bg: rgb(36, 41, 51),
    cmd_fg: rgb(236, 239, 244),
    cmd_info_fg: rgb(216, 222, 233),
    cmd_accent_fg: rgb(136, 192, 208),
    cmd_search_fg: rgb(129, 161, 193),
    error_bg: rgb(191, 97, 106),      // #bf616a
    error_fg: rgb(236, 239, 244),
};

pub const KANAGAWA: Theme = Theme {
    name: "kanagawa",
    bg: rgb(31, 31, 40),           // #1f1f28 sumiInk1
    fg: rgb(220, 215, 186),        // #dcd7ba fujiWhite
    gutter_bg: rgb(31, 31, 40),
    gutter_fg: rgb(84, 84, 109),   // #54546d sumiInk4
    gutter_current_fg: rgb(255, 158, 59), // #ff9e3b roninYellow
    tilde_fg: rgb(54, 54, 70),
    selection_bg: rgb(45, 79, 103), // #2d4f67 waveBlue2
    selection_fg: rgb(220, 215, 186),
    search_bg: rgb(255, 158, 59),
    search_fg: rgb(22, 22, 29),
    status_bg: rgb(22, 22, 29),    // #16161d sumiInk0
    status_fg: rgb(220, 215, 186),
    status_pos_bg: rgb(42, 42, 55),
    status_pos_fg: rgb(230, 195, 132),
    mode_fg: rgb(22, 22, 29),
    mode_normal: rgb(126, 156, 216),  // #7e9cd8 crystalBlue
    mode_insert: rgb(152, 187, 108),  // #98bb6c springGreen
    mode_visual: rgb(149, 127, 184),  // #957fb8 oniViolet
    mode_command: rgb(230, 195, 132), // #e6c384 carpYellow
    mode_search: rgb(122, 168, 159),  // #7aa89f waveAqua2
    cmd_bg: rgb(22, 22, 29),
    cmd_fg: rgb(220, 215, 186),
    cmd_info_fg: rgb(200, 192, 147),
    cmd_accent_fg: rgb(255, 160, 102),
    cmd_search_fg: rgb(122, 168, 159),
    error_bg: rgb(195, 64, 67),       // #c34043 autumnRed
    error_fg: rgb(220, 215, 186),
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_aliases_spaces_and_typos() {
        assert_eq!(Theme::by_name("gruvbox").unwrap().name, "gruvbox-dark");
        assert_eq!(Theme::by_name("everforest hard").unwrap().name, "everforest-hard");
        assert_eq!(Theme::by_name("everforest-soft").unwrap().name, "everforest-soft");
        assert_eq!(Theme::by_name("catppucin machiato").unwrap().name, "catppuccin-macchiato");
        assert_eq!(Theme::by_name("frappe").unwrap().name, "catppuccin-frappe");
        assert_eq!(Theme::by_name("Catppuccin Latte").unwrap().name, "catppuccin-latte");
        assert!(Theme::by_name("nonexistent-theme").is_none());
    }

    #[test]
    fn cycles_next_and_prev() {
        let first = ALL_THEMES[0];
        assert_eq!(first.next().name, ALL_THEMES[1].name);
        assert_eq!(first.prev().name, ALL_THEMES.last().unwrap().name);
    }
}
