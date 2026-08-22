fn main() {
    println!("Guess a number!");
    println!("Please input your guess:");
    let mut guess = String::new();  // Create a mutable variable to store the user's guess
    std::io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");
    println!("You guessed: {}", guess);
}
