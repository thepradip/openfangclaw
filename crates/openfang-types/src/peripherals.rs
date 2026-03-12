//! Types for hardware peripheral integration (adapted from ZeroClaw).
//!
//! Supports STM32/Nucleo, Arduino, Raspberry Pi GPIO, and ESP32 boards.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Supported board families.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BoardType {
    NucleoF401re,
    ArduinoUno,
    ArduinoUnoQ,
    RaspberryPi,
    Esp32,
    Custom(String),
}

impl std::fmt::Display for BoardType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NucleoF401re => write!(f, "nucleo-f401re"),
            Self::ArduinoUno => write!(f, "arduino-uno"),
            Self::ArduinoUnoQ => write!(f, "arduino-uno-q"),
            Self::RaspberryPi => write!(f, "raspberry-pi"),
            Self::Esp32 => write!(f, "esp32"),
            Self::Custom(name) => write!(f, "{name}"),
        }
    }
}

/// Transport method for communicating with a peripheral board.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransportType {
    Serial,
    Native,
    Bridge,
    Usb,
}

/// Configuration for a single peripheral board.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeripheralBoardConfig {
    pub board_type: BoardType,
    pub transport: TransportType,
    #[serde(default)]
    pub path: Option<String>,
    #[serde(default = "default_baud")]
    pub baud_rate: u32,
    #[serde(default)]
    pub bridge_host: Option<String>,
    #[serde(default)]
    pub bridge_port: Option<u16>,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

fn default_baud() -> u32 {
    115200
}

fn default_true() -> bool {
    true
}

/// Runtime status of a connected peripheral.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeripheralStatus {
    pub board_type: BoardType,
    pub connected: bool,
    pub transport: TransportType,
    pub path: Option<String>,
    pub tools_count: usize,
    pub last_health_check: Option<String>,
    pub error: Option<String>,
}

/// A GPIO pin configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpioPin {
    pub pin_number: u32,
    pub mode: GpioPinMode,
    pub value: Option<bool>,
    pub alias: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GpioPinMode {
    Input,
    Output,
    Pwm,
    Adc,
}

/// Memory region descriptor for MCU debugging.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryRegion {
    pub name: String,
    pub start_address: u64,
    pub size: u64,
    pub access: MemoryAccess,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryAccess {
    ReadOnly,
    ReadWrite,
    WriteOnly,
}

/// Top-level peripheral configuration section.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PeripheralsConfig {
    pub enabled: bool,
    pub boards: Vec<PeripheralBoardConfig>,
    pub pin_aliases: HashMap<String, HashMap<String, u32>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn board_type_display() {
        assert_eq!(BoardType::NucleoF401re.to_string(), "nucleo-f401re");
        assert_eq!(BoardType::RaspberryPi.to_string(), "raspberry-pi");
        assert_eq!(BoardType::Custom("stm32h7".into()).to_string(), "stm32h7");
    }

    #[test]
    fn peripheral_config_serde() {
        let json = serde_json::json!({
            "board_type": "arduino_uno",
            "transport": "serial",
            "path": "/dev/ttyACM0",
            "baud_rate": 9600,
            "enabled": true
        });
        let cfg: PeripheralBoardConfig = serde_json::from_value(json).unwrap();
        assert_eq!(cfg.board_type, BoardType::ArduinoUno);
        assert_eq!(cfg.baud_rate, 9600);
    }

    #[test]
    fn peripherals_config_defaults() {
        let cfg = PeripheralsConfig::default();
        assert!(!cfg.enabled);
        assert!(cfg.boards.is_empty());
    }
}
