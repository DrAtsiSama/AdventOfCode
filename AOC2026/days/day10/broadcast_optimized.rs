use super::*;

/// Chaque direction possede au maximum deux predecesseurs :
/// la case voisine et eventuellement la case elle-meme.
#[derive(Clone, Copy, Default)]
struct Previous {
    values: [usize; 2],
    len: usize,
}

impl Previous {
    fn push(&mut self, value: usize) {
        self.values[self.len] = value;
        self.len += 1;
    }

    fn values(&self) -> &[usize] {
        &self.values[..self.len]
    }
}

fn compact_reverse(robot: &Robot) -> Vec<[Previous; 4]> {
    let mut result = vec![[Previous::default(); 4]; robot.size()];

    for (source, targets) in robot.transitions.iter().enumerate() {
        for (direction, &target) in targets.iter().enumerate() {
            result[target][direction].push(source);
        }
    }

    result
}

/// Produit des predecesseurs des deux automates.
fn predecessors(
    state: usize,
    width: usize,
    first: &[[Previous; 4]],
    second: &[[Previous; 4]],
    mut visit: impl FnMut(usize),
) {
    let a = state / width;
    let b = state % width;

    for direction in 0..4 {
        for &pa in first[a][direction].values() {
            let base = pa * width;

            for &pb in second[b][direction].values() {
                visit(base + pb);
            }
        }
    }
}

/// V2 : BFS inverse complet avec predecesseurs compacts.
fn pair_v2(first: &Robot, second: &Robot) -> Result<usize, String> {
    let width = second.size();
    let size = first.size().checked_mul(width).ok_or("Table trop grande")?;

    let start = first.start * width + second.start;
    let goal = first.goal * width + second.goal;

    let ra = compact_reverse(first);
    let rb = compact_reverse(second);

    let mut distances = vec![INF; size];
    let mut queue = VecDeque::from([goal]);

    distances[goal] = 0;

    while let Some(state) = queue.pop_front() {
        let distance = distances[state] + 1;

        predecessors(state, width, &ra, &rb, |previous| {
            if distances[previous] == INF {
                distances[previous] = distance;
                queue.push_back(previous);
            }
        });
    }

    if distances[start] == INF {
        Err("Paire insoluble".into())
    } else {
        Ok(distances[start])
    }
}

/// V3 : distances u16 et file lineaire.
/// V4 : meme representation, arret des que le depart est atteint.
fn pair_compact(first: &Robot, second: &Robot, early_stop: bool) -> Result<usize, String> {
    const UNVISITED: u16 = u16::MAX;

    let width = second.size();
    let size = first.size().checked_mul(width).ok_or("Table trop grande")?;

    let start = first.start * width + second.start;
    let goal = first.goal * width + second.goal;

    let ra = compact_reverse(first);
    let rb = compact_reverse(second);

    let mut distances = vec![UNVISITED; size];
    let mut queue = vec![goal];

    distances[goal] = 0;

    let mut head = 0;

    while head < queue.len() {
        let state = queue[head];
        head += 1;

        if early_stop && state == start {
            return Ok(usize::from(distances[state]));
        }

        let distance = distances[state] + 1;

        // Le maximum u16 est reserve aux etats non visites.
        // On conserve une solution exacte via V2 si necessaire.
        if distance == UNVISITED {
            return pair_v2(first, second);
        }

        predecessors(state, width, &ra, &rb, |previous| {
            if distances[previous] == UNVISITED {
                distances[previous] = distance;
                queue.push(previous);
            }
        });
    }

    if distances[start] == UNVISITED {
        Err("Paire insoluble".into())
    } else {
        Ok(usize::from(distances[start]))
    }
}

/// V5 : BFS bidirectionnel sur le graphe collectif oriente.
///
/// La recherche avant utilise les transitions directes.
/// La recherche arriere utilise les vrais predecesseurs.
/// Chaque iteration traite une couche complete.
fn pair_v5(first: &Robot, second: &Robot) -> Result<usize, String> {
    const UNVISITED: u16 = u16::MAX;

    let width = second.size();
    let size = first.size().checked_mul(width).ok_or("Table trop grande")?;

    let start = first.start * width + second.start;
    let goal = first.goal * width + second.goal;

    if start == goal {
        return Ok(0);
    }

    let ra = compact_reverse(first);
    let rb = compact_reverse(second);

    let mut forward = vec![UNVISITED; size];
    let mut backward = vec![UNVISITED; size];

    forward[start] = 0;
    backward[goal] = 0;

    let mut front = vec![start];
    let mut back = vec![goal];

    let mut depth_front = 0_usize;
    let mut depth_back = 0_usize;

    let mut best = INF;

    while !front.is_empty() && !back.is_empty() {
        if best != INF && depth_front + depth_back >= best {
            return Ok(best);
        }

        if depth_front + 1 >= usize::from(UNVISITED) || depth_back + 1 >= usize::from(UNVISITED) {
            return pair_v2(first, second);
        }

        let mut next_layer = Vec::new();

        if front.len() <= back.len() {
            depth_front += 1;

            for &state in &front {
                let a = state / width;
                let b = state % width;

                for direction in 0..4 {
                    let next =
                        first.transitions[a][direction] * width + second.transitions[b][direction];

                    if forward[next] == UNVISITED {
                        forward[next] = depth_front as u16;
                        next_layer.push(next);

                        if backward[next] != UNVISITED {
                            best = best.min(depth_front + usize::from(backward[next]));
                        }
                    }
                }
            }

            front = next_layer;
        } else {
            depth_back += 1;

            for &state in &back {
                predecessors(state, width, &ra, &rb, |previous| {
                    if backward[previous] == UNVISITED {
                        backward[previous] = depth_back as u16;
                        next_layer.push(previous);

                        if forward[previous] != UNVISITED {
                            best = best.min(depth_back + usize::from(forward[previous]));
                        }
                    }
                });
            }

            back = next_layer;
        }
    }

    if best == INF {
        Err("Paire insoluble".into())
    } else {
        Ok(best)
    }
}

pub(in super::super) fn solve(input: &str, version: usize) -> Result<u128, String> {
    let regions = parse_input(input)?;

    regions.iter().try_fold(1_u128, |product, region| {
        let robots = build_robots(region)?;

        let minimum = match robots.len() {
            0 => 0,
            1 => robots[0].distances[robots[0].start],
            2 => {
                let first = &robots[0];
                let second = &robots[1];

                match version {
                    2 => pair_v2(first, second),
                    3 => pair_compact(first, second, false),
                    4 => pair_compact(first, second, true),
                    5 => pair_v5(first, second),
                    _ => Err("Version inconnue".into()),
                }?
            }
            _ => {
                let patterns = build_patterns(&robots)?;
                astar(&robots, &patterns)?.distance
            }
        };

        product
            .checked_mul(minimum as u128)
            .ok_or_else(|| "Depassement du produit".into())
    })
}
