pub fn is_armstrong_number(num: u32) -> bool {
    // num = 153
    // exponent is the length of num
    // sum of characters in num to the exponent
    // if that sum = num, return true
    // let exponent = num.checked_ilog10().unwrap_or(0) + 1;
    let num_string = num.to_string();
    let exponent = num_string.len() as u32;

    let mut sum = 0;

    for c in num_string.chars() {
        sum += c.to_digit(10).unwrap().pow(exponent);
    }

    sum == num
}
