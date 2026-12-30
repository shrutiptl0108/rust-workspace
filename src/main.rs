const NUMBER: i32 = 3;

fn main() {
    
    println!("Number: {NUMBER}");
    variable1();
    variable2();
    variables3();
    variables4();
    variables5();
}

fn variable1() {
    // Added the missing keyword.
    let x = 5;

    println!("x has the value {x}");
}

fn variable2() {
    // Change the line below to fix the compiler error - initialize x with a value.
    let x: i32 = 10;

    if x == 10 {
        println!("x is ten!");
    } else {
        println!("x is not ten!");
    }
}

fn variables3() {
     // Change the line below to fix the compiler error - initialize x with a value.
    let x: i32 = 42;

    println!("Number {x}");
}

fn variables4() {
    let mut x = 3;
    println!("Number {x}");

    x = 5; // Don't change this line
    println!("Number {x}");
}

fn variables5() {
    let number = "T-H-R-E-E"; // Don't change this line
    println!("Spell a number: {number}");

    // Fix the compiler error by changing the line below without renaming the variable using let.
    let number = 3;
    println!("Number plus two is: {}", number + 2);
}