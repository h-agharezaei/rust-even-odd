fn main() {
    let num = 6;
    let mut number_status: &str = "Odd";
    if check_even_odd(num) {
        number_status = "Even";
    } 
        println!("number {} is {}", num, number_status);
    
}

fn check_even_odd(num: i32) -> bool {
    if num % 2 == 0 {
        return true;
    }
    
    return false;
}