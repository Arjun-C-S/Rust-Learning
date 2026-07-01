/* This is a comment */

fn main() {

    let name = "Arjun";
    let age = 26;
    let mut greeting = "good evening..."; // use mut to reassign a variables value in the program
    
    let my_num = 10; // integer i32
    let my_double = 5.66; // float
    let my_letter = 'A'; // charecter
    let my_bool = true; // boolean
    let my_text = "something"; // string
    
    println!("{} {} {} {} {}", my_num, my_double, my_letter, my_bool, my_text);
    
    /* you can also do this for all */
    let my_num_dup: i32 = 5;         // integer
    let my_double_dup: f64  = 5.99;   // float
    let my_letter_dup: char  = 'D';    // character
    let my_bool_dup: bool  = true;     // boolean
    let my_text_dup: &str  = "Hello";  // string
    
    println!("{} {} {} {} {}", my_num_dup, my_double_dup, my_letter_dup, my_bool_dup, my_text_dup);

    const THIS_IS_A_CONSTANT_INTEGER: i32 = 10; // ignoring type specification for constants will throw an error in Rust

    const THIS_IS_A_CONSTANT_CHAR: char = 'A';

    println!("Constants : {} {}", THIS_IS_A_CONSTANT_INTEGER, THIS_IS_A_CONSTANT_CHAR);
   
    // age = 25; This will throw an error
    
    println!("Hi {}", greeting); // If im not using the greeting value before changing it, the reassigning statement will throw an error

    greeting = "good morning...";

    println!("Hello, world!!!"); // This is also a comment
    
    println!("Hi {} {}, you are {} old", name, greeting, age);

    let random_number = 10;

    if random_number > 10 {
        println!("Random Number is greater than 10");
    } else if random_number < 10 {
        println!("Random Number is less than 10");
    } else {
        println!("Random Number is 10");
    }

    let day = 6;

   match day {
    1 | 2 | 3 | 4 | 5 => println!("Weekday :("),
    6 | 7 => println!("Weekend... :)"),
    _ => println!("Invalid day!!!"),
    }

   let mut count = 1;

   loop {
        if count > 3 {
            break;
        }

        println!("Loop running count is {}", count);

        count += 1;
    }

   let mut counter = 1;

   let result = loop {
       if counter > 3 {
            break counter;
       }

       println!("Loop is running counter is {}", counter);

       counter += 1;
   };

   println!("value of result is {}", result);

   let mut while_counter = 1;

   while while_counter < 5 {
        println!("while counter value {}", while_counter);

        while_counter += 1;
   }

   fn sample_function() {
        println!("This is a sample function");
   }

   sample_function();

   fn sample_fun2 (name: &str) {
    println!("Hi {}", name);
   }

   sample_fun2("Arjun");

   fn add(a: i32, b: i32) -> i32 {
        a + b
   }

   let sum = add(5, 2);

   println!("sum = {}", sum);
   
   let string1 = String::from("sample string 1");

   let string2 = String::from("sample string 2");

   let result = string1 + &string2;

   println!("{}", result);


   let a = 10;
   let b = a; // here rust will not throw an error because its a primitive data type

   println!("a : {}", a);
   println!("b : {}", b);


   let mut str1 = String::from("something");
   // let str2 = str1;

   let str2 = &mut str1;

   str2.push_str(" is pending..."); // this will only work if the reference to str1 is mutable

   // println!("str1 : {}", str1); // this will throw an error since the ownership of the string is moved from str1 to str2
   println!("str2 : {}", str2); // This will work since we are borrowing from str1
   println!("str1 : {}", str1);
}
