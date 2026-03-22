/**
 * [INPUT]: 依赖 serialport crate
 * [OUTPUT]: 对外提供 list_ports()
 * [POS]: serial 模块入口，macOS 串口枚举
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

/// 串口信息
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SerialPortInfo {
    pub name: String,
    pub description: String,
}

/// 枚举系统可用串口（macOS 仅返回 /dev/cu.* 设备）
pub fn list_ports() -> Vec<SerialPortInfo> {
    serialport::available_ports()
        .unwrap_or_default()
        .into_iter()
        .filter(|p| p.port_name.starts_with("/dev/cu."))
        .map(|p| {
            let description = match &p.port_type {
                serialport::SerialPortType::UsbPort(info) => {
                    let product = info.product.as_deref().unwrap_or("USB Serial");
                    let mfr = info.manufacturer.as_deref().unwrap_or("");
                    if mfr.is_empty() {
                        product.to_string()
                    } else {
                        format!("{product} ({mfr})")
                    }
                }
                serialport::SerialPortType::BluetoothPort => "Bluetooth".into(),
                serialport::SerialPortType::PciPort => "PCI".into(),
                _ => "Serial Port".into(),
            };
            SerialPortInfo {
                name: p.port_name,
                description,
            }
        })
        .collect()
}
