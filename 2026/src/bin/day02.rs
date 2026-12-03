use std::collections::VecDeque;

fn main() {
    let input = aoc::read_input();

    let mut waypoints = VecDeque::from(['r', 'o', 'y', 'g', 'b', 'v']);

    let mut distance = 0;

    for operation in input.chars() {
        println!("Operation: {:?}", operation);

        let mut steps = 0;

        loop {
            println!(
                "Waypoint {:?} - Delta distance: {}",
                Some(waypoints.front()),
                steps
            );

            waypoints.rotate_left(1);
            steps += 1;
            if waypoints.front() == Some(&operation) {
                println!(
                    "Found operation: {:?}, steps traveled: {}",
                    operation, steps
                );
                break;
            }
        }

        distance += steps;
    }

    println!("Part 1 - Distance: {}", distance);
}
