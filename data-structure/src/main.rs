use std::collections::HashMap;

enum Direction {
    Up,
    Down,
    Left,
    Right,
}

enum Login_Status {
    Success(String),
    Error(String),
}

fn main() {
    let fruits = ["apple", "banana", "orange"];

    println!("0th index of fruits arrya is {}", fruits[0]);

    for fruit in fruits {
        println!("fruit is {}", fruit);
    }

    let mut vegetables = vec!["beans", "carrot", "potato"];

    vegetables.push("leaves");

    for veg in &vegetables {
        println!("These are vegetables {}", veg);
    }

    let person = ("Arjun", 26, true);

    println!("Hi my name is {}", person.0);

    let mut capital_cities = HashMap::new();

    capital_cities.insert("France", "Paris");

    capital_cities.insert("Japan","Tokyo");

    println!("Capital city of Japan is {}", capital_cities["Japan"]);

    for (country, city) in &capital_cities {
        println!("{} is a city in country {}", city, country);
    }

    struct Person {
        name: String,
        age: u32,
        can_vote: bool,
    }

    let user = Person { name: String::from("Arjun"), age: 26, can_vote: true };

    println!("Person name is {}", user.name);
    println!("Person age is {}", user.age);
    println!("Can this person vote? {}", user.can_vote);

    let my_direction = Direction::Left;

    match my_direction {
        Direction::Up => println!("Going Up"),
        Direction::Down => println!("Down"),
        Direction::Left => println!("Left"),
        Direction::Right => println!("Right"),
    }

    let result1 = Login_Status::Success(String::from("Welcome John"));
    let result2 = Login_Status::Error(String::from("Incorrect Password"));

    match result2 {
        Login_Status::Success(message) => println!("Success: {}", message),
        Login_Status::Error(message) => println!("Error: {}", message),
    }
}
