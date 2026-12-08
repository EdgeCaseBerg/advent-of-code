use std::collections::HashMap;
use std::fs;

fn main() {
    let raw_data = fs::read_to_string("src/input.txt").expect("bad input data");
    eprintln!("p1: {:?}", part1(&raw_data));
    eprintln!("p2: {:?}", part2(&raw_data));
}
fn part1(input: &str) -> (isize, isize) {
    let mut facts = parse_facts(&input);
    eprintln!("facts1:{}", facts.len());
    solve("SHOVEL", &mut facts)
}
fn part2(input: &str) -> Point {
    // parse 2 uses a plain vector because if we dont we lose
    // information we NEED that part 1 didn't care about. It's
    // devilish that the input files are designed to trick you into
    // not noticing that until you really look deep at it and follow
    // X around for a while.
    let mut facts = parse_facts2(&input);
    // Given the fuckery of math, we'll use f64 instead of integers to avoid rounding issues
    #[derive(Debug)]
    struct Equation {
        terms: HashMap<String, f64>,
        rhs: (f64, f64),
    }
    fn fact_to_equation(fact: Fact, name: String) -> Equation {
        match fact {
            // P is at x,y can be rearanged into P * 1.0 = (x,y)
            Fact::At((x, y)) => Equation {
                terms: HashMap::from([(name, 1.0)]),
                rhs: (x as f64, y as f64),
            },
            // P is between a and b is also the same as P * 2 - a - b = 0
            // since midpoint is a + b over 2, and float fuckery means division is
            // to be avoided, so re-arrange terms
            Fact::Between(a, b) => Equation {
                terms: HashMap::from([(name, 2.0), (a, -1.0), (b, -1.0)]),
                rhs: (0.0, 0.0),
            },
            // P is dx,dy from A, so dx,dy = A - P or flipped, P - A = dx,dy
            Fact::IsFrom((dx, dy), from) => Equation {
                terms: HashMap::from([(name, 1.0), (from, -1.0)]),
                rhs: (dx as f64, dy as f64),
            },
        }
    }
    let mut equations_to_solve: Vec<(String, Equation)> = facts
        .into_iter()
        .map(|(k, fact)| (k.to_owned(), fact_to_equation(fact, k)))
        .collect();
    // For Gaussian elimination each equation needs to only care about 1 pivot.
    // So now we have the inglorious task of finding the factor, multiplying it
    // against our coefficients and rhs to cancel things out
    impl Equation {
        fn eliminate(&mut self, name: &str, other: &Equation) {
            let Some(my_term) = self.terms.get(name) else {
                // this equation doesn't care about that term (it is canceled or irrelevant)
                return;
            };
            let Some(their_term) = other.terms.get(name) else {
                return;
            };
            let factor = my_term / their_term;
            for (name, coefficient) in &other.terms {
                *self.terms.entry(name.to_string()).or_insert(0.0) -= factor * coefficient;
            }
            self.rhs.0 -= factor * other.rhs.0;
            self.rhs.1 -= factor * other.rhs.1;
            // any term which is 0 can now be removed (float fuckery aside)
            self.terms.retain(|_, c| c.abs() > 1e-9);
        }
    }
    let mut solved: HashMap<String, Equation> = HashMap::new();
    for (_, mut equation) in equations_to_solve {
        // Attempt to solve some variables.
        for (pivot, known) in &solved {
            equation.eliminate(pivot, known);
        }
        // Select a pivot from the terms we still have (or skip)
        let Some(pivot) = equation.terms.keys().next() else {
            continue;
        };
        // Now try to remove our pivot from any previously solved eqs
        for known in solved.values_mut() {
            known.eliminate(pivot, &equation)
        }
        // Now that we've simplified as much as we can in this pass
        // save the results for the next loop:
        solved.insert(pivot.to_string(), equation);
    }

    // At this point we SHOULD have a solved row with X as its pivot
    let row = solved
        .get("X")
        .filter(|row| row.terms.len() == 1)
        .expect("Well that didnt work");
    let scale = row.terms["X"];
    let x = row.rhs.0 / scale;
    let y = row.rhs.1 / scale;
    (x as isize, y as isize)
}

fn solve(for_var: &str, facts: &mut HashMap<String, Fact>) -> (isize, isize) {
    let initial_fact: Fact = facts.get(for_var).expect("no facts?").clone(); /*
    ⠀⠀⢠⣶⣾⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
    ⠀⣠⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
    ⣀⠈⣯⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
    ⠿⢿⣿⣿⣿⣿⡏⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
    ⠠⣿⠟⠛⠛⠃⠁⢹⣿⣿⣿⣿⣿⡿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
    ⠀⠙⠀⠀⠀⠀⠀⡿⢋⣼⣿⣿⠟⣡⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
    ⠀⠀⢠⣤⣤⣄⠀⣡⣿⣿⠟⣡⣾⣿⣿⣿⣿⣿⣿⡘⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
    ⠀⠀⢈⣿⣿⠁⣼⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣇⠸⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡟⣿⣿⣿
    ⠀⣴⣿⣿⡇⣰⣿⣿⣿⣿⣿⣿⣿⣿⠿⠟⠁⢠⣿⣿⣆⠻⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⢀⣿⣿⣿
    ⠀⢻⣿⣿⡀⠻⠿⠿⠿⠿⠛⠛⠁⠀⠀⠀⢀⣼⣿⣿⣿⡀⠙⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠃⣼⣿⣿⣿
    ⣷⡄⠙⢿⡇⠀⠀⠀⠀⠀⠀⠀⠀⠀⢀⣴⣾⣿⣿⣿⣿⣷⡄⠀⠉⠻⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠁⣼⣿⣿⣿⡿
    ⣿⣿⣆⢀⣧⠀⠀⠀⢀⣀⣤⣶⣶⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣷⣄⠀⠀⠈⠙⠛⠟⠛⠛⠛⠛⠛⠛⠛⠻⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⠃⣴⣿⣿⡿⠋⢀
    ⣿⣿⣿⣿⣿⣧⣄⠀⠹⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣷⣤⣀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠤⢄⠈⠻⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡟⢁⣼⣿⠟⠁⢀⣴⣿
    ⣿⣿⣿⣿⣿⣿⣿⣾⡀⠘⠻⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠻⣿⣿⣿⣿⣿⣷⣦⣤⣄⣀⠀⠀⠀⠀⠀⠈⠻⠀⢻⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠋⢠⡿⠋⠀⣠⣴⣿⣿⣿
    ⢿⣿⣿⣿⣿⣿⣿⠿⠿⠓⢀⠈⠻⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠀⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣷⣶⣤⡀⠀⠀⠀⠈⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠟⠁⠐⠋⠀⣠⣾⣿⣿⣿⣿⣿
    ⣸⣿⣿⣯⡿⠏⠁⠀⠀⠀⠀⠀⠀⠈⠀⣀⣀⠈⠉⠻⡿⣿⣿⣀⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣦⣄⠀⠈⣿⣿⣿⣿⣿⣿⡿⠋⠀⠀⠀⠀⣠⣾⣿⣿⣿⣿⣿⣿⣿
    ⢸⣿⡟⠃⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⣼⣯⡀⠀⠀⠀⠀⢻⣿⠈⣿⣿⣿⣿⡿⠿⠛⠛⠛⠿⣛⣿⣿⣿⣿⣿⣿⣿⣷⡄⢹⣿⣿⣿⣿⡏⢀⣠⣤⠀⠀⢸⣿⣿⣿⣿⣿⣿⣿⣿⣿
    ⠀⠛⠁⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢸⣿⡏⠀⠀⠐⠛⠀⢸⡇⣠⣿⣿⡿⠏⢀⣠⣤⠀⠀⠀⠀⠈⠛⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⠋⣠⠾⢛⠁⠀⠀⢛⣿⣿⣿⣿⣿⣿⣿⣿⣿
    ⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢠⣄⠙⠧⡀⠂⠀⠀⠀⣾⣧⣿⣿⡟⠁⢀⣾⣿⠇⠀⠀⣀⠀⠀⠀⠀⠹⢻⣿⣿⣿⣿⣿⣿⠋⢠⣶⠏⠰⠁⠀⠀⠀⠀⠘⠿⣿⣿⣿⣿⣿⣿⣿
    ⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢸⣿⡿⠶⠤⠄⠀⠀⣰⣿⡋⣿⣿⣧⠀⢸⣿⣿⠀⠀⠘⠟⠀⠀⢸⡄⠀⣸⣿⣿⣿⣿⣿⠃⢀⡜⠁⠀⠀⠀⠀⠀⠀⠀⠀⠀⠻⣿⣿⣿⣿⣿⣿
    ⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢸⣿⣿⣷⣶⣶⣾⣿⣿⠋⣼⣿⣿⣿⣇⠈⢻⣿⡄⠠⣄⡀⠄⢀⣾⠟⢀⣿⣿⣿⣿⣿⠃⣠⠟⠋⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠙⠻⢻⣿⣿
    ⠀⠀⠀⠢⡀⠀⠀⠀⠀⠀⠀⠤⠀⣿⣿⣿⣿⣿⣿⡿⠃⣼⣿⣿⣿⡅⢿⠇⢢⣈⡉⠒⠀⠀⠀⣩⣤⣶⣾⣿⣿⣿⣿⠷⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠈⠉⠛
    ⠀⠀⠀⠀⠀⠑⠤⣀⠉⠳⠤⣤⠀⢹⣿⣷⣿⣿⡟⠀⣜⣿⣿⣿⣿⣿⣿⣷⣄⣈⣉⣛⣛⣛⣋⣡⣼⣿⣿⣿⣿⣟⠏⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
    ⠀⠀⠀⠀⠀⠀⠀⠈⠉⠂⠀⠀⠀⢸⣿⣿⣿⡟⢀⣾⣽⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣟⣛⣛⣻⣿⣿⠋⠠⠀⡀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
    ⠀⠀⠀⠀⠀⠀⠀⠀⠐⣶⣶⡄⠀⣾⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣹⡏⠀⠀⢰⠁⠐⠀⠀⠀⠀⠀⠀⢀⡀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
    ⠀⠀⠀⠀⠀⠀⠀⠀⠸⢿⣿⠃⣸⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡟⣽⡟⠐⣷⣄⡁⣸⣿⣿⣾⠂⠀⠠⠀⢰⠇⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
    ⠀⠀⠀⠀⠀⠀⠀⠀⠀⠂⠀⢠⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠟⣾⣿⣿⣿⣿⣿⣿⣿⣿⣿⣰⡿⠀⠀⢦⠈⠻⣿⣿⣿⣿⣷⣄⡀⠀⠋⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
    ⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⣰⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⠟⢁⣴⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⠁⠀⠀⠀⠀⠀⠿⢿⣿⣿⣿⣿⣿⡓⣶⣶⣄⡀⠀⠀⠀⠀⠀⠀⠀⠀⠀
    ⠀⠀⠀⠀⠀⠀⠀⠀⠀⠸⠿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠟⠋⣩⣴⣶⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⠁⠀⠀⠀⠀⠀⠀⠀⠀⠈⠙⠋⠙⠛⠻⢿⣿⣿⣿⣦⡀⠀⠀⠀⠀⠀⠀⠀
    ⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢷⣮⣽⣿⣿⣿⣿⠟⢋⣤⣴⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⠁⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠙⠻⣿⣿⣿⣦⠀⠀⠀⠀⠀⠀
    ⠀⠀⠀⠀⠀⠀⠀⠀⠀⠂⠀⠙⠿⠛⣿⣋⣀⠘⠻⠿⠿⠿⠿⠿⠿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡟⠁⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠉⠙⠂⠀⠀⠀⠀⠀
    ⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⣿⡃⠈⠻⠿⡿⠿⣿⣿⣿⣶⣤⡉⠻⣿⣿⣿⣿⣿⡟⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
    ⠀⠀⠀⠀⠀⠈⠀⠀⠀⠀⠀⠀⠀⢸⣿⡇⠀⠀⢀⣸⣦⣤⣤⣉⣙⣛⣿⣆⡙⠏⢿⣿⠋⠀⠀⠀⡇⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
     */
    // dfs down the known values until you've resolved them all to At(p) types
    let mut q = vec![for_var.clone().to_owned()];
    while let Some(variable) = q.pop() {
        // eprintln!("Walk: {variable}");
        let Some(fact) = facts.get(&variable) else {
            // we don't know anything about this variable yet, so come back later.
            continue;
        };
        let vars = fact.variables();
        match fact {
            Fact::At(p) => {
                // we know var is p. terminal point in the walk.
            }
            Fact::IsFrom(d, other) => {
                let can_solve = facts.get(other).is_some_and(|f| !f.has_variable());
                if can_solve {
                    let Some(Fact::At(p)) = facts.get(other) else {
                        panic!("logical error {:?}", (variable, facts));
                    };
                    let x = p.0 + d.0;
                    let y = p.1 + d.1;
                    // eprintln!("Resolving {variable} to {x},{y}");
                    facts.insert(variable.clone(), Fact::At((x, y)));
                    q.push(variable.clone());
                } else {
                    q.push(variable.clone());
                    q.push(other.clone());
                }
            }
            Fact::Between(a, b) => {
                let a_is_solved = facts.get(a).is_some_and(|f| !f.has_variable());
                let b_is_solved = facts.get(b).is_some_and(|f| !f.has_variable());
                if a_is_solved && b_is_solved {
                    let Some(Fact::At(position_a)) = facts.get(a) else {
                        panic!("logical error {:?}", (variable, facts));
                    };
                    let Some(Fact::At(position_b)) = facts.get(b) else {
                        panic!("logical error {:?}", (variable, facts));
                    };
                    let (x, y) = between(*position_a, *position_b);
                    // eprintln!("Resolving {variable} to {x},{y}");
                    facts.insert(variable.clone(), Fact::At((x, y)));
                    q.push(variable.clone());
                } else {
                    q.push(variable.clone());
                    if !a_is_solved {
                        q.push(a.clone());
                    }
                    if !b_is_solved {
                        q.push(b.clone());
                    }
                }
            }
        }
        for var in vars {
            let Some(dependent) = facts.get(&var) else {
                // we don't know anything, come back later when we do
                q.push(var.clone());
                continue;
            };
            match dependent {
                Fact::At(p) => {
                    // we know var is p. terminal point in the walk.
                }
                Fact::IsFrom(d, other) => {
                    let can_solve = facts.get(other).is_some_and(|f| !f.has_variable());
                    if can_solve {
                        let Some(Fact::At(p)) = facts.get(other) else {
                            panic!("logical error {:?}", (var, facts));
                        };
                        let x = p.0 + d.0;
                        let y = p.1 + d.1;
                        // eprintln!("Resolving {var} to {x},{y}");
                        facts.insert(var, Fact::At((x, y)));
                        q.push(variable.clone());
                    } else {
                        q.push(variable.clone());
                        q.push(var.clone());
                        q.push(other.clone());
                    }
                }
                Fact::Between(a, b) => {
                    let a_is_solved = facts.get(a).is_some_and(|f| !f.has_variable());
                    let b_is_solved = facts.get(b).is_some_and(|f| !f.has_variable());
                    if a_is_solved && b_is_solved {
                        let Some(Fact::At(position_a)) = facts.get(a) else {
                            panic!("logical error {:?}", (var, facts));
                        };
                        let Some(Fact::At(position_b)) = facts.get(b) else {
                            panic!("logical error {:?}", (var, facts));
                        };
                        let (x, y) = between(*position_a, *position_b);
                        // eprintln!("Resolving {var} to {x},{y}");
                        facts.insert(var, Fact::At((x, y)));
                        q.push(variable.clone());
                    } else {
                        q.push(variable.clone());
                        q.push(var.clone());
                        if !a_is_solved {
                            q.push(a.clone());
                        }
                        if !b_is_solved {
                            q.push(b.clone());
                        }
                    }
                }
            }
        }
    }
    let Some(Fact::At(p)) = facts.get(for_var) else {
        panic!("failed to solve shovel {:?}", facts);
    };
    *p
}
type Point = (isize, isize);
type Delta = (isize, isize);
#[derive(Debug, Clone, PartialEq)]
enum Fact {
    At(Point),
    IsFrom(Delta, String),
    Between(String, String),
}
impl Fact {
    fn has_variable(&self) -> bool {
        match &self {
            Fact::At(_) => false,
            _ => true,
        }
    }
    fn variables(&self) -> Vec<String> {
        match &self {
            Fact::IsFrom(_, v) => vec![v.clone()],
            Fact::Between(a, b) => vec![a.to_owned(), b.to_owned()],
            _ => vec![],
        }
    }
}
fn parse_facts(input: &str) -> HashMap<String, Fact> {
    input
        .lines()
        .filter(|l| !l.is_empty())
        .map(|line| {
            let mut words = line.split(" ").map(|w| w.trim()).filter(|w| *w != "is");
            let variable = words.next().expect("no variable name?").to_owned();
            let sentinel = words.next().expect("line not long enough");
            let fact = match sentinel.chars().nth(0).expect("invalid input") {
                '+' | '-' => {
                    let [x, y] = sentinel.split(",").collect::<Vec<_>>()[..] else {
                        panic!("couldn't parse at tuple for {}", sentinel);
                    };
                    let delta = (
                        x.parse().expect("could not parse x"),
                        y.parse().expect("could not parse y"),
                    );
                    words.next(); // skip "from"
                    let from = words
                        .next()
                        .expect(&format!("no variable in from clause? {line}"))
                        .to_string();
                    Fact::IsFrom(delta, from)
                }
                'a' => {
                    let [x, y] = words
                        .next()
                        .expect("no tuple to parse")
                        .split(",")
                        .collect::<Vec<_>>()[..]
                    else {
                        panic!("couldn't parse at tuple for {}", sentinel);
                    };
                    let location = (
                        x.parse().expect("could not parse x"),
                        y.parse().expect("could not parse y"),
                    );
                    Fact::At(location)
                }
                'b' => {
                    let variable1 = words
                        .next()
                        .expect("first variable missing in between statement");
                    words.next(); // skip "and"
                    let variable2 = words
                        .next()
                        .expect("second variable missing in between statement");
                    Fact::Between(variable1.to_owned(), variable2.to_owned())
                }
                _ => unreachable!("bad input"),
            };

            (variable, fact)
        })
        .collect()
}
fn parse_facts2(input: &str) -> Vec<(String, Fact)> {
    input
        .lines()
        .filter(|l| !l.is_empty())
        .map(|line| {
            let mut words = line.split(" ").map(|w| w.trim()).filter(|w| *w != "is");
            let variable = words.next().expect("no variable name?").to_owned();
            let sentinel = words.next().expect("line not long enough");
            let fact = match sentinel.chars().nth(0).expect("invalid input") {
                '+' | '-' => {
                    let [x, y] = sentinel.split(",").collect::<Vec<_>>()[..] else {
                        panic!("couldn't parse at tuple for {}", sentinel);
                    };
                    let delta = (
                        x.parse().expect("could not parse x"),
                        y.parse().expect("could not parse y"),
                    );
                    words.next(); // skip "from"
                    let from = words
                        .next()
                        .expect(&format!("no variable in from clause? {line}"))
                        .to_string();
                    Fact::IsFrom(delta, from)
                }
                'a' => {
                    let [x, y] = words
                        .next()
                        .expect("no tuple to parse")
                        .split(",")
                        .collect::<Vec<_>>()[..]
                    else {
                        panic!("couldn't parse at tuple for {}", sentinel);
                    };
                    let location = (
                        x.parse().expect("could not parse x"),
                        y.parse().expect("could not parse y"),
                    );
                    Fact::At(location)
                }
                'b' => {
                    let variable1 = words
                        .next()
                        .expect("first variable missing in between statement");
                    words.next(); // skip "and"
                    let variable2 = words
                        .next()
                        .expect("second variable missing in between statement");
                    Fact::Between(variable1.to_owned(), variable2.to_owned())
                }
                _ => unreachable!("bad input"),
            };

            (variable, fact)
        })
        .collect()
}
fn between(a: Point, b: Point) -> Point {
    // 10623,13546 and 10379,13888 -> 10501,13717
    let x = (a.0 + b.0) / 2;
    let y = (a.1 + b.1) / 2;
    (x, y)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example1() {
        let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";
        let location = part1(&input);
        assert_eq!((10185, 13797), location);
    }
    #[test]
    fn parse_at() {
        let parsed = parse_facts("A is at 10606,13707");
        assert_eq!(Fact::At((10606, 13707)), *parsed.get("A").unwrap());
    }
    #[test]
    fn parse_from() {
        let parsed = parse_facts("B is +17,-161 from A");
        assert_eq!(
            Fact::IsFrom((17, -161), "A".to_owned()),
            *parsed.get("B").unwrap()
        );
    }
    #[test]
    fn parse_between() {
        let parsed = parse_facts("SHOVEL is between F and C");
        assert_eq!(
            Fact::Between("F".to_owned(), "C".to_owned()),
            *parsed.get("SHOVEL").unwrap()
        );
    }
    #[test]
    fn parse_basic_math_skills() {
        assert_eq!((10501, 13717), between((10623, 13546), (10379, 13888)));
    }
}
