use std::fmt;

#[derive(Debug, PartialEq)]
pub enum GetDeviceError {
    RoomNotFound(String),
    DeviceNotFound { room: String, device: String },
}

impl fmt::Display for GetDeviceError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::RoomNotFound(room) => write!(f, "Комната {room} не найдена"),
            Self::DeviceNotFound { room, device } => {
                write!(f, "Устройство {device} не найдено в комнате {room}")
            }
        }
    }
}

impl std::error::Error for GetDeviceError {}
