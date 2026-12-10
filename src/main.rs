// Read file
// Deserialise
// Knapsack
// Sorted Output

// The reasoning behind the code:
// If we have a set that is overbudget, any supersets of that set will also be overbudget
// (assuming no "negative cost" items -> those would be chosen automatically, given the bound is a maximum cost -> This program doesn't automatically chose them, but I would think if it goes through all combinations, it would show those solutions as well anyway?)
// So we start with a vector of single item sets,
// and every pass,
//{
// we add the underbudget sets to the solutions list,
// prune the overbudget ones,
// add the smallest supersets of each set to the list (only if a superset exists)
//}
// until the vector is empty
//
// What this effectively does is create a tree of all subsets, and prunes the branches that are overbudget
// If you only wanted the best n solutions, you could improve this search by starting somewhere in the middle of the tree,
// and either going "up" or "down" the tree by either getting the superset or the inverse of getting the superset
// You'd have to make sure the greedy local branch search doesn't mean you miss any solutions on branches you'd never get to

// since we only care about combinations and not permutations,
// when getting the superset, we only add items that occur after the furthest item in the available list that's already been added
// -> If we start with [A, B], the next iteration is [AB] (because the smallest superset of A is AB and B does not have a superset)

use serde::Deserialize;
use tabled::{Table, Tabled, settings::Style};

#[derive(Deserialize, Debug, Clone, PartialEq)]
struct Item {
    #[serde(rename = "itemName")]
    item_name: String,
    value: u32,
    weight: f32, // Cost
}

#[derive(Deserialize, Debug, Clone)]
struct Subset(Vec<Item>);
impl Subset {
    fn get_total_value(&self) -> u32 {
        self.0.iter().map(|item| item.value).sum::<u32>()
    }
    fn get_total_weight(&self) -> f32 {
        self.0.iter().map(|item| item.weight).sum::<f32>()
    }
    /// Generates all valid supersets by appending one item from `all_items`
    /// that appears strictly after the last item in the current subset.
    fn get_supersets(&self, all_items: &[Item]) -> Vec<Subset> {
        // Use try_fold to verify canonical order and find the exact index
        // where we can start appending new items.
        let next_start = self.0.iter().try_fold(0, |start, item| {
            all_items[start..]
                .iter()
                .position(|x| x == item)
                .map(|pos| start + pos + 1)
        });

        // If valid, map the remaining slice of all_items into new supersets
        match next_start {
            Some(start_idx) => all_items[start_idx..]
                .iter()
                .map(|item| {
                    let mut new_items = self.0.clone();
                    new_items.push(item.clone());
                    Subset(new_items)
                })
                .collect(),
            None => Vec::new(),
        }
    }
}

fn main() {
    let budget: f32 = 10.03;
    let items_json = std::fs::read_to_string("appstore_games.json").unwrap();
    let all_items: Vec<Item> = serde_json::from_str(&items_json).unwrap();

    let mut possible_subsets: Vec<Subset> = all_items
        .iter()
        .map(|item| Subset(vec![item.clone()]))
        .collect();

    let mut valid_solutions = Vec::new();

    while !possible_subsets.is_empty() {
        // 1. Prune overbudget sets
        // 2. Add valid sets to solutions list
        // 3. Find supersets to current sets (without repeats)
        possible_subsets.retain(|subset| subset.get_total_weight() < budget + 0.01);
        if possible_subsets.is_empty() {
            break;
        }

        valid_solutions.extend(possible_subsets.clone());

        possible_subsets = possible_subsets
            .iter()
            .flat_map(|subset| subset.get_supersets(&all_items))
            .collect();
    }

    // EVERYTHING AFTER THIS IS TO MAKE THE OUTPUT FANCY

    // Sorted before weight becomes a string to list 10.00 after 9.00
    valid_solutions.sort_by(|a, b| {
        b.get_total_value().cmp(&a.get_total_value()).then_with(|| {
            a.get_total_weight()
                .partial_cmp(&b.get_total_weight())
                .unwrap_or(std::cmp::Ordering::Equal)
        })
    });

    #[derive(Tabled)]
    struct SolutionOutputForm {
        #[tabled(rename = "Items")]
        items_as_str: String,
        #[tabled(rename = "Total Value")]
        total_value: u32,
        #[tabled(rename = "Total Cost")]
        total_weight: String,
    }

    // Map the sorted solutions into the output form and format total_weight to 2dp
    let solutions_output: Vec<SolutionOutputForm> = valid_solutions
        .iter()
        .map(|solution| SolutionOutputForm {
            items_as_str: solution
                .0
                .iter()
                .map(|item| item.item_name.as_str())
                .collect::<Vec<&str>>()
                .join(", "),
            total_value: solution.get_total_value(),
            // Format float to 2 decimal places (ensures trailing zeros like .50 are kept)
            total_weight: format!("{:.2}", solution.get_total_weight()),
        })
        .collect();

    let mut table = Table::new(solutions_output);
    table.with(Style::modern_rounded());

    println!("{}", table);
}
