use crate::{Reporter, SmartDevice};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug)]
pub struct Room {
    id: Uuid,
    devices: HashMap<String, SmartDevice>,
}

impl Room {
    pub fn new(devices: impl IntoIterator<Item = (String, SmartDevice)>) -> Self {
        let id = Uuid::new_v4();
        Self {
            id,
            devices: devices.into_iter().collect(),
        }
    }

    pub fn with_id(id: Uuid, devices: impl IntoIterator<Item = (String, SmartDevice)>) -> Self {
        Self {
            id,
            devices: devices.into_iter().collect(),
        }
    }

    pub fn get_id(&self) -> Uuid {
        self.id
    }

    pub fn get_device(&self, key: &str) -> Option<&SmartDevice> {
        self.devices.get(key)
    }

    pub fn get_device_mut(&mut self, key: &str) -> Option<&mut SmartDevice> {
        self.devices.get_mut(key)
    }

    pub fn add_device(&mut self, key: String, device: SmartDevice) {
        self.devices.insert(key, device);
    }

    pub fn remove_device(&mut self, key: &str) -> Option<SmartDevice> {
        self.devices.remove(key)
    }
}

impl Reporter for Room {
    fn print_report(&self) {
        println!("Отчет по комнате (устройств: {}):", self.devices.len());
        for device in self.devices.values() {
            device.print_report();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::outlet::Outlet;
    use crate::thermometer::Thermometer;

    #[test]
    fn test_devices() {
        let room = Room::new(vec![
            (
                "термометр 1".to_string(),
                SmartDevice::Thermometer(Thermometer::new(22.0)),
            ),
            (
                "розетка 1".to_string(),
                SmartDevice::Outlet(Outlet::new(true, 150.0)),
            ),
            (
                "термометр 2".to_string(),
                SmartDevice::Thermometer(Thermometer::new(19.5)),
            ),
        ]);
        assert_eq!(room.devices.len(), 3);
    }

    #[test]
    fn test_get_device() {
        let room = Room::with_id(
            Uuid::new_v4(),
            vec![(
                "термометр 1".to_string(),
                SmartDevice::Thermometer(Thermometer::new(22.0)),
            )],
        );

        if let SmartDevice::Thermometer(thermometer) = room
            .get_device("термометр 1")
            .unwrap_or_else(|| panic!("Device with key 'термометр 1' not found"))
        {
            assert_eq!(thermometer.get_temperature(), 22.0);
        } else {
            panic!("Must be thermometer");
        }
    }

    #[test]
    fn test_get_device_not_found() {
        let room = Room::new(vec![(
            "термометр 1".to_string(),
            SmartDevice::Thermometer(Thermometer::new(22.0)),
        )]);
        let not_found_device = room.get_device("розетка 1");
        assert!(not_found_device.is_none());
    }

    #[test]
    fn test_add_device() {
        let mut room = Room::new(vec![]);
        room.add_device(
            "термометр 1".to_string(),
            SmartDevice::Thermometer(Thermometer::new(22.0)),
        );
        assert!(room.get_device("термометр 1").is_some());
        assert_eq!(room.devices.len(), 1);
    }

    #[test]
    fn test_remove_device() {
        let mut room = Room::new(vec![(
            "термометр 1".to_string(),
            SmartDevice::Thermometer(Thermometer::new(22.0)),
        )]);
        assert!(room.remove_device("термометр 1").is_some());
        assert!(room.remove_device("термометр 1").is_none());
        assert!(room.devices.is_empty());
    }
}
