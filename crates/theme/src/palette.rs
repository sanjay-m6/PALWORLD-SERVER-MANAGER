//! Raw color palettes for Dark, Light, and High-Contrast appearance modes.

/// Phase 2 dark palette hex constants.
pub mod dark {
    pub const BG_PRIMARY: u32 = 0x09_0E_17;
    pub const BG_SECONDARY: u32 = 0x10_18_24;
    pub const SURFACE: u32 = 0x19_25_36;
    pub const SURFACE_ELEVATED: u32 = 0x22_30_44;
    pub const SURFACE_INTERACTIVE: u32 = 0x1E_2C_40;
    pub const SURFACE_SELECTED: u32 = 0x15_3B_4D;
    pub const SURFACE_DISABLED: u32 = 0x13_1C_29;
    pub const ACCENT_PRIMARY: u32 = 0x32_D4_F5;
    pub const ACCENT_HOVER: u32 = 0x5A_DF_F8;
    pub const ACCENT_PRESSED: u32 = 0x1C_B8_DA;
    pub const ACCENT_FOREGROUND: u32 = 0x09_0E_17;
    pub const ACCENT_SECONDARY: u32 = 0x81_8C_F8;
    pub const SUCCESS: u32 = 0x34_D3_99;
    pub const WARNING: u32 = 0xFB_BF_24;
    pub const DANGER: u32 = 0xFB_71_85;
    pub const INFO: u32 = 0x38_BD_F8;
    pub const TEXT_PRIMARY: u32 = 0xF3_F6_FB;
    pub const TEXT_SECONDARY: u32 = 0xA2_AE_C0;
    pub const TEXT_MUTED: u32 = 0x84_92_A8;
    pub const TEXT_DISABLED: u32 = 0x5B_67_7A;
    pub const BORDER_SUBTLE: u32 = 0x33_45_5E;
    pub const BORDER_DEFAULT: u32 = 0x42_56_73;
    pub const BORDER_STRONG: u32 = 0x64_7A_99;
    pub const SHADOW: u32 = 0x00_00_00;
}

/// Phase 2 light palette hex constants.
pub mod light {
    pub const BG_PRIMARY: u32 = 0xF1_F5_F9;
    pub const BG_SECONDARY: u32 = 0xE8_EE_F5;
    pub const SURFACE: u32 = 0xFF_FF_FF;
    pub const SURFACE_ELEVATED: u32 = 0xF8_FA_FC;
    pub const SURFACE_INTERACTIVE: u32 = 0xEE_F4_FA;
    pub const SURFACE_SELECTED: u32 = 0xD9_F3_FA;
    pub const SURFACE_DISABLED: u32 = 0xE2_E8_F0;
    pub const ACCENT_PRIMARY: u32 = 0x00_7D_96;
    pub const ACCENT_HOVER: u32 = 0x00_66_7B;
    pub const ACCENT_PRESSED: u32 = 0x00_51_62;
    pub const ACCENT_FOREGROUND: u32 = 0xFF_FF_FF;
    pub const ACCENT_SECONDARY: u32 = 0x55_48_C8;
    pub const SUCCESS: u32 = 0x04_78_57;
    pub const WARNING: u32 = 0xA1_62_07;
    pub const DANGER: u32 = 0xBE_12_3C;
    pub const INFO: u32 = 0x03_69_A1;
    pub const TEXT_PRIMARY: u32 = 0x10_18_28;
    pub const TEXT_SECONDARY: u32 = 0x47_55_69;
    pub const TEXT_MUTED: u32 = 0x64_74_8B;
    pub const TEXT_DISABLED: u32 = 0x94_A3_B8;
    pub const BORDER_SUBTLE: u32 = 0xCB_D5_E1;
    pub const BORDER_DEFAULT: u32 = 0x94_A3_B8;
    pub const BORDER_STRONG: u32 = 0x47_55_69;
    pub const SHADOW: u32 = 0x0F_17_2A;
}

/// High-contrast dark palette exceeding WCAG AAA where practical.
pub mod high_contrast {
    pub const BG_PRIMARY: u32 = 0x00_00_00;
    pub const BG_SECONDARY: u32 = 0x0A_0A_0F;
    pub const SURFACE: u32 = 0x11_13_19;
    pub const SURFACE_ELEVATED: u32 = 0x1C_20_2B;
    pub const SURFACE_INTERACTIVE: u32 = 0x24_2B_3A;
    pub const SURFACE_SELECTED: u32 = 0x00_47_5A;
    pub const SURFACE_DISABLED: u32 = 0x17_17_17;
    pub const ACCENT_PRIMARY: u32 = 0x5C_E6_FF;
    pub const ACCENT_HOVER: u32 = 0x99_F0_FF;
    pub const ACCENT_PRESSED: u32 = 0x2B_D2_F2;
    pub const ACCENT_FOREGROUND: u32 = 0x00_00_00;
    pub const ACCENT_SECONDARY: u32 = 0xB4_BC_FF;
    pub const SUCCESS: u32 = 0x5F_F0_B5;
    pub const WARNING: u32 = 0xFF_D7_5E;
    pub const DANGER: u32 = 0xFF_8A_9B;
    pub const INFO: u32 = 0x7D_D3_FC;
    pub const TEXT_PRIMARY: u32 = 0xFF_FF_FF;
    pub const TEXT_SECONDARY: u32 = 0xE2_E8_F0;
    pub const TEXT_MUTED: u32 = 0xC4_CE_DC;
    pub const TEXT_DISABLED: u32 = 0x88_92_A0;
    pub const BORDER_SUBTLE: u32 = 0x94_A3_B8;
    pub const BORDER_DEFAULT: u32 = 0xE2_E8_F0;
    pub const BORDER_STRONG: u32 = 0xFF_FF_FF;
    pub const SHADOW: u32 = 0x00_00_00;
}
