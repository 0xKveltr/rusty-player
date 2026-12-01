use std::io;

fn main() {
    println!("Введите 1 число: ");
    let mut input_num1 = String::new();
    io::stdin().read_line(&mut input_num1).expect("ошибка");

    println!("Введите 2 число: ");
    let mut input_num2 = String::new();
    io::stdin().read_line(&mut input_num2).expect("ошибка");

    println!("Выберите действие: 1: +\n2: -\n3: *\n4: /");
    let mut input_action = String::new();
    io::stdin().read_line(&mut input_action).expect("ошибка");

    let number1: i32 = input_num1.trim().parse().expect("ошибка");
    let number2: i32 = input_num2.trim().parse().expect("ошибка");

    let result: i32 = input_action.trim().parse().expect("ошибка");

    match result 
    {
        1 => println!("Вывод: {}", number1 + number2),
        2 => println!("Вывод: {}", number1 - number2),
        3 => println!("Вывод: {}", number1 * number2),
        4 => println!("Вывод: {}", number1 / number2),
        _ => println!("Неизвестное действие")
    }
}
