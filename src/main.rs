use serialport::available_ports;
use pretty_env_logger;
#[macro_use] extern crate log;

fn main() {

    // initialise logging
    pretty_env_logger::init();
    info!("lstty - list serial ports");

    // print serial ports
    match available_ports() {

        Ok(mut ports) => {
            ports.sort_by(|a, b| {
                fn split(name: &str) -> (&str, Option<u64>) {
                    let suffix_len = name.chars().rev()
                        .take_while(|c| c.is_ascii_digit())
                        .count();
                    let (prefix, suffix) = name.split_at(name.len() - suffix_len);
                    (prefix, suffix.parse::<u64>().ok())
                }
                split(&a.port_name).cmp(&split(&b.port_name))
            });

            info!("{} serial ports found:", ports.len());
            for port in ports {

                // determine port details string
                let mut details = String::new();

                // add port type
                details.push_str(format!("{:9}", match port.port_type {
                    serialport::SerialPortType::BluetoothPort => "bluetooth",
                    serialport::SerialPortType::PciPort       => "pci",
                    serialport::SerialPortType::UsbPort(_)    => "usb",
                    serialport::SerialPortType::Unknown       => "unknown",
                }).as_str());

                // if the port is a usb device, add extra info
                match port.port_type {
                    serialport::SerialPortType::UsbPort(info) => {
                        details.push_str(
                            format!("{:04x}:{:04x} {}", 
                                info.vid, info.pid, 
                                match info.product {
                                    Some(name) => name.to_string(),
                                    None => "".to_string(),
                                }
                        ).as_str());
                    }

                    // ignore if not a usb device
                    _ => {}
                }

                // print port details
                println!("{:14} {}",  port.port_name, details);
            }

        }

        Err(e) => {
            error!("Failed to retrieve serial ports: {e}");
        }

    }
}
