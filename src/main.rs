use std::io::stdin;

const OPERATORS: [char; 4] = ['+', '-', '*', '/'];

fn main() {
    println!("Enter an expression:");
    let mut expression = enter_expression();
    let is_valid = validate_expression(&mut expression);
    if !is_valid{
        println!("expression is not valid");
        return;
    }
    let calculate = calculate_expression(expression);
    println!("Result: {:?}", calculate);
}

fn enter_expression() -> String {
    let mut expression = String::new();
    stdin().read_line(&mut expression).expect("failed to read line");
    expression
}

fn validate_expression(expression: &mut String) -> bool {
    expression.retain(|c| !c.is_whitespace());
    if expression.is_empty() ||
        expression.chars().any(|c| c.is_alphabetic()) ||
        expression.contains("(") || expression.contains(")") {
        return false
    }

    let char: Vec<char> = expression.chars().collect();
    if OPERATORS.contains(&char[0]) || OPERATORS.contains(&char[expression.len()-1]) {
        return false
    }

    let mut i = 0;
    while i < expression.len() {
        if let Some(&next) = char.get(i + 1){
            if OPERATORS.contains(&char[i]) && OPERATORS.contains(&next){
                return false
            }
        }
        i += 1;
    }
    true
}

fn parse_expression(expression: String) -> Result<(Vec<f64>, Vec<char>), String> {
    let mut numbers: Vec<f64> = Vec::new();
    let mut operators: Vec<char> = Vec::new();
    let mut current_number = String::new();
    for char in expression.chars() {
        if char.is_ascii_digit() || char == '.' {
            current_number.push(char);
        } else if OPERATORS.contains(&char) {
            let number = current_number.parse::<f64>()
                .map_err(|_| format!("invalid parsing: {current_number}"))?;
            numbers.push(number);
            current_number.clear();
            operators.push(char);
        }
    }

    let last_number = current_number.parse::<f64>()
        .map_err(|_| format!("invalid parsing: {current_number}"))?;
    numbers.push(last_number);
    Ok((numbers, operators))
}

fn calculate_expression(expression: String) -> Result<f64, String> {
    let (mut numbers, mut operators) = parse_expression(expression)?;
    let mut i = 0;
    while i < operators.len() {
        let operator = operators[i];
        if operator == '*' || operator == '/' {
            let left = numbers[i];
            let right = numbers[i + 1];
            let result = match operator {
                '*' => left * right,
                '/' if right != 0.0 => left / right,
                '/' => return Err("division by zero".to_string()),
                _ => return Err(format!("undefined operator: {operator}"))};
            numbers[i] = result;
            numbers.remove(i + 1);
            operators.remove(i);
        } else {
            i += 1;
        }
    }
    let mut result = numbers[0];
    for (i, operator) in operators.iter().enumerate() {
        let right = numbers[i + 1];
        result = match operator {
            '+' => result + right,
            '-' => result - right,
            _ => return Err(format!("opérateur inattendu : {operator}")),
        };
    }
    Ok(result)
}