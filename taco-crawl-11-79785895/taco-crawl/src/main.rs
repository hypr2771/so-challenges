use core::fmt;
use std::collections::LinkedList;

use itertools::Itertools;

fn main() {
    let mut spots: LinkedList<TacoSpot> = LinkedList::new();

    spots.push_front(TacoSpot::new(1, (2, 8), 7));
    spots.push_front(TacoSpot::new(2, (15, 3), 17));
    spots.push_front(TacoSpot::new(3, (6, 6), 8));
    spots.push_front(TacoSpot::new(4, (20, 15), 30));
    spots.push_front(TacoSpot::new(5, (11, 2), 12));
    spots.push_front(TacoSpot::new(6, (14, 1), 15));
    spots.push_front(TacoSpot::new(7, (7, 3), 5));
    spots.push_front(TacoSpot::new(8, (1, 12), 12));
    spots.push_front(TacoSpot::new(9, (3, 6), 3));
    spots.push_front(TacoSpot::new(10, (14, 13), 18));

    let best_route = find_best_route(spots);

    // Recompute tastiness
    let mut tastiness = 0;
    let mut distance = 0.0;
    let mut prev = TacoSpot::new(0, (0, 0), 0);
    let mut curr;

    println!("Route:");
    for i in 0..best_route.len() {
        tastiness += prev.tastiness;
        curr = best_route.get(i).unwrap().clone();
        distance += prev.distance_to(&curr);
        println!("  Spot: {}", curr);
        prev = curr;
    }

    tastiness += prev.tastiness;

    println!(
        "Route:                        [{}]",
        best_route.iter().map(|x| x.id).join(", ")
    );
    println!("Total tastiness:              {}", tastiness);
    println!("Total distance:               {}", distance);
    println!(
        "Total tastiness per distance: {}",
        tastiness as f32 / distance
    );
}

pub(crate) fn find_best_route(spots: LinkedList<TacoSpot>) -> Vec<TacoSpot> {
    let start = TacoSpot::new(0, (0, 0), 0);

    let mut best: f32 = 0.0;
    let mut best_route = Vec::new();

    // Create combinations of all spots
    for i in 1..9 {
        for combo in spots.iter().combinations(i) {
            // Create all permutations of those combinations
            let routes = combo.into_iter().cloned().permutations(i);

            for mut route in routes {
                // Add start point
                // After testing, this seems useless, need to think on why
                // Because it could think starting from 20,15 spot would be better otherwise
                route.insert(0, start.clone());

                let mut accumulated_tastiness: u16 = 0;
                let mut accumulated_distance = 0.0;
                let mut curr;
                let mut next;

                for j in 0..route.len() - 1 {
                    curr = route.get(j).unwrap();
                    next = route.get(j + 1).unwrap();

                    accumulated_tastiness += curr.tastiness + next.tastiness;
                    accumulated_distance += curr.distance_to(&next);
                }

                let average_tastiness_per_distance =
                    accumulated_tastiness as f32 / accumulated_distance as f32;
                if average_tastiness_per_distance > best {
                    best = average_tastiness_per_distance;
                    // Remove start point
                    route.remove(0);
                    best_route = route;
                }
            }
        }
    }

    best_route
}

#[derive(Clone)]
pub(crate) struct Coordinates {
    x: i16,
    y: i16,
}

impl Coordinates {
    pub(crate) fn new(x: i16, y: i16) -> Self {
        Self { x, y }
    }
}

impl fmt::Display for Coordinates {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({x: >2},{y: >2})", x = self.x, y = self.y)
    }
}

#[derive(Clone)]
pub(crate) struct TacoSpot {
    id: u16,
    coordinates: Coordinates,
    tastiness: u16,
}

impl TacoSpot {
    pub(crate) fn new(id: u16, coordinates: (i16, i16), tastiness: u16) -> Self {
        Self {
            id,
            coordinates: Coordinates::new(coordinates.0, coordinates.1),
            tastiness,
        }
    }

    pub fn distance_to(&self, that: &TacoSpot) -> f32 {
        ((self.coordinates.x - that.coordinates.x).pow(2) as f32
            + (self.coordinates.y - that.coordinates.y).pow(2) as f32)
            .sqrt()
    }
}

impl fmt::Display for TacoSpot {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "{id: >2} | {coordinates} | {tastiness: >2}",
            id = self.id,
            coordinates = self.coordinates,
            tastiness = self.tastiness
        )
    }
}
