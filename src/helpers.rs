pub fn get_random_temperature() -> f64 {
    rand::random_range(-40.0..50.0)
}

pub fn get_random_power() -> f64 {
    rand::random_range(1.0..100.0)
}

#[macro_export]
macro_rules! build_room {
    ($($key:expr => $device:expr),* $(,)?) => {{
        let mut room = $crate::Room::new(vec![]);
        $(room.add_device($key, $device);)*
        room
    }};
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Outlet, Thermometer};

    #[test]
    fn test_get_random_temperature() {
        for _ in 0..10 {
            let temperature = get_random_temperature();
            assert!((-40.0..50.0).contains(&temperature));
        }
    }

    #[test]
    fn test_get_random_power() {
        for _ in 0..10 {
            let power = get_random_power();
            assert!((1.0..100.0).contains(&power));
        }
    }

    #[test]
    fn test_build_room() {
        let room = build_room!(
            "термометр 1".to_string() => Thermometer::new(22.0).into(),
            "розетка 1".to_string() => Outlet::new(true, 10.0).into(),
        );

        assert!(room.get_device("термометр 1").is_some());
        assert!(room.get_device("розетка 1").is_some());
    }
}
