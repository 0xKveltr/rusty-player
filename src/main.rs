use std::io;


fn input_cmd() -> f32 {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("ошибка ввода");
    let number = input.trim().parse().expect("вы ввели не число ");
    number
}


fn main() {
    println!("Введите свой вес: ");
    let weight: f32 = input_cmd(); // Вес

    println!("Введите свой рост: ");
    let height: f32 = input_cmd(); // Рост

    let bmi = weight / (height * height);

    if bmi <= 18.5 {
        println!("Ты скелет");
    } else if bmi > 18.5 && bmi < 24.9 {
        println!("нормальный вес");
    } else if bmi > 25.0 && bmi < 29.9 {
        println!("избыточный вес");
    } else if bmi > 30.0 {
        println!("ожирение ");
    }
}
