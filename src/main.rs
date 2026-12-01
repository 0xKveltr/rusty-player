use std::io;


fn input_cmd() -> i32 {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("ошибка ввода");
    let number = input.trim().parse().expect("вы ввели не число ");
    number
}


fn main() {
    println!("Введите 1 число: ");
    let input_num1: i32 = input_cmd();

    println!("Введите 2 число: ");
    let input_num2: i32 = input_cmd();

    println!("Выберите действие: 1: +\n2: -\n3: *\n4: /");
    let input_action: i32 = input_cmd();

    let number1: i32 = input_num1;
    let number2: i32 = input_num2;

    let result: i32 = input_action;

    match result 
    {
        1 => println!("Вывод: {}", number1 + number2),
        2 => println!("Вывод: {}", number1 - number2),
        3 => println!("Вывод: {}", number1 * number2),
        4 => println!("Вывод: {}", number1 / number2),
        _ => println!("Неизвестное действие")
    }
}
