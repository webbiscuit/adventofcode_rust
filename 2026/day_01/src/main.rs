use std::{collections::HashMap, io::{self, prelude::*}, num::ParseIntError, str::FromStr};

#[derive(Debug, Eq, Hash, PartialEq, Clone, Copy)]
struct ContainerIdNumber(usize);

impl FromStr for ContainerIdNumber {
    type Err = ParseIntError;
    
    fn from_str(val: &str) -> Result<Self, Self::Err> {
        Ok(Self(val.parse()?))
    }
}

struct IdList(Vec<ContainerIdNumber>);

impl IdList {
    fn new(ids: Vec<ContainerIdNumber>) -> Self {
        Self(ids)
    }

    pub fn most_common(&self, count: usize) -> Vec<ContainerIdNumber> {
        let mut counter = HashMap::<ContainerIdNumber, usize>::new();

        for id in &self.0 {
            *counter.entry(*id).or_insert(0) += 1;
        }

        let mut entries: Vec<_> = counter.into_iter().collect();
        entries.sort_unstable_by_key(|e| std::cmp::Reverse(e.1));
        entries.into_iter().take(count).map(|(id, _)| id).collect()
    }

    pub fn least_common(&self, count: usize) -> Vec<ContainerIdNumber> {
        let mut counter = HashMap::<ContainerIdNumber, usize>::new();

        for id in &self.0 {
            *counter.entry(*id).or_insert(0) += 1;
        }

        let mut entries: Vec<_> = counter.into_iter().collect();
        entries.sort_unstable_by_key(|e| e.1);
        entries.into_iter().take(count).map(|(id, _)| id).collect()
    }
}

fn main() -> std::io::Result<()> {
    let stdin = io::stdin();
    let ids: Vec<ContainerIdNumber> = stdin.lock().lines().map(|l| l.unwrap().parse().unwrap()).collect();
    let id_list = IdList::new(ids);
    let three_most_common = id_list.most_common(3);
    // dbg!(&three_most_common);
    let answer = three_most_common.iter().fold(1, |acc,e| acc * e.0); 
    println!("Multiplying the three IDs that appear most often gives {}.", answer);

    let three_least_common = id_list.least_common(3);
    // dbg!(&three_least_common);
    let answer = three_least_common.iter().fold(1, |acc,e| acc * e.0); 
    println!("Multiplying the three IDs that appear least often gives {}.", answer);

    Ok(())
}