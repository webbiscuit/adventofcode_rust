use std::io::{self, prelude::*};

type Voltage = u32;
type Bank = Vec<Voltage>;

fn find_largest_voltage(bank: &Bank) -> Voltage {
    if bank.len() < 2 {
        return 0;
    }

    let (tens_ix, tens) = bank[..bank.len() - 1].iter().enumerate().rev().max_by_key(|(_, x)| *x).unwrap();
    let units = bank[tens_ix + 1..].iter().max().unwrap();

    tens * 10 + units
}

fn to_bank(row: &str) -> Bank {
    row.chars().map(|c| c.to_digit(10).expect("Not a number")).collect()
}



fn parse_input(lines: &[String]) -> Vec<Bank> {
    let mut banks = Vec::new();

    for line in lines {
        let bank = to_bank(line);
        banks.push(bank);
    }

    banks
}

fn main() -> std::io::Result<()> {
    let stdin = io::stdin();
    let lines: Vec<String> = stdin.lock().lines().map(|l| l.unwrap()).collect();
    let banks = parse_input(&lines);

    let output: u32 = banks.iter().map(|b| find_largest_voltage(b)).sum();

    println!("Total output voltage is {output}.");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    use test_case::test_case;

    #[test_case("", 0)]
    #[test_case("1", 0)]
    #[test_case("11", 11)]
    #[test_case("987654321111111", 98)]
    #[test_case("811111111111119", 89)]
    #[test_case("234234234234278", 78)]
    #[test_case("818181911112111", 92)]
    fn test_largest_voltage(row: &str, expected: u32) {
        let largest_voltage = find_largest_voltage(&to_bank(row));

        assert_eq!(largest_voltage, expected);
    }
}