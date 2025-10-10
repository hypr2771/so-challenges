use std::f32;

#[derive(Clone, Copy)]
struct TacoSpot {
    id: u16,
    x: i16,
    y: i16,
    tastiness: u16,
}

impl TacoSpot {
    const fn new(id: u16, coordinates: (i16, i16), tastiness: u16) -> Self {
        Self {
            id,
            x: coordinates.0,
            y: coordinates.1,
            tastiness,
        }
    }

    #[inline(always)]
    fn distance_to(&self, that: &TacoSpot) -> f32 {
        let dx = (self.x - that.x) as f32;
        let dy = (self.y - that.y) as f32;
        (dx * dx + dy * dy).sqrt()
    }
}

fn main() {
    let spots = vec![
        TacoSpot::new(1, (2, 8), 7),
        TacoSpot::new(2, (15, 3), 17),
        TacoSpot::new(3, (6, 6), 8),
        TacoSpot::new(4, (20, 15), 30),
        TacoSpot::new(5, (11, 2), 12),
        TacoSpot::new(6, (14, 1), 15),
        TacoSpot::new(7, (7, 3), 5),
        TacoSpot::new(8, (1, 12), 12),
        TacoSpot::new(9, (3, 6), 3),
        TacoSpot::new(10, (14, 13), 18),
    ];

    let best_route = find_best_route(&spots);

    let mut total_taste = 0;
    let mut total_dist = 0.0;
    let mut prev = TacoSpot::new(0, (0, 0), 0);

    println!("Route:");
    for spot in &best_route {
        total_taste += spot.tastiness;
        total_dist += prev.distance_to(spot);
        println!(
            "  Spot: {:>2} | ({:>2},{:>2}) | {:>2}",
            spot.id, spot.x, spot.y, spot.tastiness
        );
        prev = *spot;
    }

    println!(
        "\nRoute:                        [{}]",
        best_route
            .iter()
            .map(|x| x.id.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    );
    println!("Total tastiness:              {}", total_taste);
    println!("Total distance:               {}", total_dist);
    println!(
        "Total tastiness per distance: {}",
        total_taste as f32 / total_dist
    );
}

/// Exact optimum route finder using Held–Karp dynamic programming
fn find_best_route(spots: &[TacoSpot]) -> Vec<TacoSpot> {
    let n = spots.len();
    let start = TacoSpot::new(0, (0, 0), 0);

    // Precompute distances (include start)
    let mut dist = vec![vec![0.0; n + 1]; n + 1];
    for i in 0..n {
        for j in 0..n {
            dist[i + 1][j + 1] = spots[i].distance_to(&spots[j]);
        }
        dist[0][i + 1] = start.distance_to(&spots[i]);
        dist[i + 1][0] = dist[0][i + 1];
    }

    let max_mask = 1usize << n;
    let mut best_ratio = 0.0;
    let mut best_path = Vec::new();

    // Dynamic programming tables
    let mut dp = vec![vec![f32::INFINITY; n]; max_mask];
    let mut parent = vec![vec![None; n]; max_mask];
    let mut taste = vec![0u16; max_mask];

    // Initialize base cases
    for i in 0..n {
        let mask = 1 << i;
        dp[mask][i] = dist[0][i + 1];
        taste[mask] = spots[i].tastiness;
    }

    // DP transition
    for mask in 1..max_mask {
        // Precompute tastiness for this mask
        if taste[mask] == 0 {
            let mut sum = 0;
            for i in 0..n {
                if mask & (1 << i) != 0 {
                    sum += spots[i].tastiness;
                }
            }
            taste[mask] = sum;
        }

        for j in 0..n {
            if mask & (1 << j) == 0 {
                continue;
            }
            let prev_mask = mask ^ (1 << j);
            if prev_mask == 0 {
                continue;
            }

            let mut best_dist = dp[mask][j];
            let mut best_prev = None;

            for k in 0..n {
                if prev_mask & (1 << k) == 0 {
                    continue;
                }
                let cand = dp[prev_mask][k] + dist[k + 1][j + 1];
                if cand < best_dist {
                    best_dist = cand;
                    best_prev = Some(k);
                }
            }
            if best_dist < dp[mask][j] {
                dp[mask][j] = best_dist;
                parent[mask][j] = best_prev;
            }
        }

        // Evaluate this subset (any endpoint)
        for j in 0..n {
            if mask & (1 << j) == 0 {
                continue;
            }
            let d = dp[mask][j];
            if d.is_finite() && d > 0.0 {
                let ratio = taste[mask] as f32 / d;
                if ratio > best_ratio {
                    best_ratio = ratio;
                    best_path = reconstruct_path(&parent, mask, j, spots);
                }
            }
        }
    }

    best_path
}

fn reconstruct_path(
    parent: &Vec<Vec<Option<usize>>>,
    mut mask: usize,
    mut j: usize,
    spots: &[TacoSpot],
) -> Vec<TacoSpot> {
    let mut path = Vec::new();
    while let Some(p) = parent[mask][j] {
        path.push(spots[j]);
        mask ^= 1 << j;
        j = p;
    }
    path.push(spots[j]);
    path.reverse();
    path
}
