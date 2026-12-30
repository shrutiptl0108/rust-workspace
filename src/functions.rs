
fn main() {
    call_me(); // Don't change this line
    call_me1(3); // Example call with an argument
    call_me2(4);

    let original_price = 51;
    println!("Your sale price is {}", sale_price(original_price));

    let answer = square(3);
    println!("The squareee of 3 is {answer}");
}

// *** Function 1 exercise ***
// TODO: Add some function with the name `call_me` without arguments or a return value.
fn call_me() {
    println!("Hello from call_me!");
}

// *** Function 2 exercise ***
// TODO: Add the missing type of the argument `num` after the colon `:`.
fn call_me1(num: i32) {
    for i in 0..num {
        println!("Ring! Call number {}", i + 1);
    }
}


// *** Function 3 exercise ***
fn call_me2(num: u8) {
    for i in 0..num {
        println!("Ring! Call number {}", i + 1);
    }
}

// This store is having a sale where if the price is an even number, you get 10
// Rustbucks off, but if it's an odd number, it's 3 Rustbucks off.
// Don't worry about the function bodies themselves, we are only interested in
// the signatures for now.

fn is_even(num: i64) -> bool {
    num % 2 == 0
}

// TODO: Fix the function signature.
fn sale_price(price: i64) -> i64 {
    if is_even(price) {
        price - 10
    } else {
        price - 3
    }
}

// TODO: Fix the function body without changing the signature.
fn square(num: i32) -> i32 {
    num * num
}