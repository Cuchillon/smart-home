use smart_home::{
    GetDeviceError, Outlet, Reporter, Room, SmartDevice, SmartHome, Thermometer, build_room,
    get_random_power, get_random_temperature,
};

fn print_report(reporter: &impl Reporter) {
    reporter.print_report();
}

fn main() {
    // Ключи комнат и устройств — смысловые имена
    let room_1 = Room::new(vec![
        (
            "термометр 1".to_string(),
            SmartDevice::Thermometer(Thermometer::new(get_random_temperature())),
        ),
        (
            "розетка 1".to_string(),
            SmartDevice::Outlet(Outlet::new(true, get_random_power())),
        ),
    ]);

    // Комната через макрос build_room
    let room_2 = build_room!(
        "термометр 1".to_string() => Thermometer::new(get_random_temperature()).into(),
        "розетка 1".to_string() => Outlet::new(true, get_random_power()).into(),
    );

    let mut home = SmartHome::new(vec![
        ("кухня".to_string(), room_1),
        ("гостиная".to_string(), room_2),
    ]);

    // Отчеты о доме, отдельной комнате и отдельном устройстве
    println!("### Отчеты через обобщенную функцию\n");
    println!("-- Отчет по дому:");
    print_report(&home);
    println!("-- Отчет по комнате «кухня»:");
    if let Some(room) = home.get_room("кухня") {
        print_report(room);
    }
    println!("-- Отчет по устройству «розетка 1» из комнаты «кухня»:");
    match home.get_room_device("кухня".to_string(), "розетка 1".to_string()) {
        Ok(device) => print_report(device),
        Err(error) => println!("Не удалось получить устройство: {error}"),
    }

    // Динамическое добавление/удаление комнат
    println!("\n### Динамическое добавление/удаление комнат\n");
    let room_3 = build_room!("термометр 1".to_string() => Thermometer::new(get_random_temperature()).into());
    println!("-> Добавляем комнату «спальня»");
    home.add_room("спальня".to_string(), room_3);
    print_report(&home);

    println!("-> Удаляем комнату «гостиная»");
    if home.remove_room("гостиная").is_some() {
        println!("Комната «гостиная» удалена");
    }
    print_report(&home);

    // Динамическое добавление/удаление устройств
    println!("\n### Динамическое добавление/удаление устройств\n");
    println!("-> Добавляем «розетка 2» в комнату «кухня»");
    if let Some(room) = home.get_room_mut("кухня") {
        room.add_device(
            "розетка 2".to_string(),
            SmartDevice::Outlet(Outlet::new(false, get_random_power())),
        );
    }
    if let Some(room) = home.get_room("кухня") {
        print_report(room);
    }

    println!("-> Удаляем «розетка 2» из комнаты «кухня»");
    if let Some(room) = home.get_room_mut("кухня")
        && room.remove_device("розетка 2").is_some()
    {
        println!("Розетка «розетка 2» удалена");
    }
    if let Some(room) = home.get_room("кухня") {
        print_report(room);
    }

    // Обработка ошибок
    println!("\n### Обработка ошибок\n");

    println!("-> Ищем розетку «розетка 1» в комнате «кухня»:");
    match home.get_room_device("кухня".to_string(), "розетка 1".to_string()) {
        Ok(SmartDevice::Outlet(outlet)) => {
            println!(
                "   Розетка найдена, сейчас: {}",
                if outlet.is_on() { "ВКЛ" } else { "ВЫКЛ" }
            );
        }
        Ok(_) => println!("   Устройство не является розеткой"),
        Err(error) => println!("   Ошибка: {error}"),
    }

    println!("-> Ищем устройство в несуществующей комнате:");
    match home.get_room_device("балкон".to_string(), "розетка 1".to_string()) {
        Ok(_) => println!("   Устройство неожиданно найдено"),
        Err(GetDeviceError::RoomNotFound(room)) => {
            println!("   Комната {room} не найдена");
        }
        Err(error) => println!("   {error}"),
    }

    println!("-> Выключаем розетку «розетка 1» через изменяемый доступ:");
    if let Some(room) = home.get_room_mut("кухня")
        && let Some(SmartDevice::Outlet(outlet)) = room.get_device_mut("розетка 1")
    {
        outlet.turn_off();
        println!("   Розетка выключена");
    }

    println!("-> Ищем несуществующее устройство в комнате «кухня»:");
    match home.get_room_device("кухня".to_string(), "кондиционер".to_string()) {
        Ok(_) => println!("   Устройство неожиданно найдено"),
        Err(error) => println!("   {error}"),
    }

    println!("\n### Итоговый отчет\n");
    print_report(&home);
}
