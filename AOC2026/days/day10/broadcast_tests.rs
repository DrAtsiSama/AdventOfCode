use super::*;
use std::collections::HashSet;
use std::time::Instant;

const EXAMPLE: &str = include_str!("example.txt");
const PERSONAL: &str = include_str!("input.txt");

fn region(input: &str) -> Region {
    let mut regions = parse_input(input).unwrap();
    assert_eq!(regions.len(), 1);
    regions.remove(0)
}

fn robots(input: &str) -> Vec<Robot> {
    build_robots(&region(input)).unwrap()
}

fn robot(input: &str) -> Robot {
    let mut group = robots(input);
    assert_eq!(group.len(), 1);
    group.remove(0)
}

fn minimum(input: &str) -> usize {
    solve_region(&region(input)).unwrap().distance
}

fn pair_minimum(input: &str) -> usize {
    let group = robots(input);
    assert_eq!(group.len(), 2);

    let distances = pair_distances(&group[0], &group[1]).unwrap();

    distances[group[0].start * group[1].size() + group[1].start]
}

/// Reference exhaustive sans heuristique.
fn exhaustive_bfs(group: &[Robot]) -> Option<usize> {
    let start = initial_state(group);
    let goal = goal_state(group);

    let mut visited = HashSet::from([start.clone()]);
    let mut queue = VecDeque::from([(start, 0_usize)]);

    while let Some((state, distance)) = queue.pop_front() {
        if state == goal {
            return Some(distance);
        }

        for direction in 0..4 {
            let next = broadcast_move(&state, group, direction);

            if visited.insert(next.clone()) {
                queue.push_back((next, distance + 1));
            }
        }
    }

    None
}

fn simulate(group: &[Robot], commands: &str) -> Vec<usize> {
    let mut state = initial_state(group);

    for command in commands.bytes() {
        let direction = match command {
            b'U' => 0,
            b'R' => 1,
            b'D' => 2,
            b'L' => 3,
            _ => panic!("Instruction invalide"),
        };

        state = broadcast_move(&state, group, direction);
    }

    state
}

#[test]
fn test_01_single_robot() {
    assert_eq!(robots("@S").len(), 1);
}

#[test]
fn test_02_two_robots() {
    assert_eq!(robots("@S#@S").len(), 2);
}

#[test]
fn test_03_three_robots() {
    assert_eq!(robots("@S#@S#@S").len(), 3);
}

#[test]
fn test_04_no_robot() {
    assert!(robots("...").is_empty());
}

#[test]
fn test_05_missing_shelter() {
    assert!(build_robots(&region("@..")).is_err());
}

#[test]
fn test_06_unreachable_shelter() {
    assert!(build_robots(&region("@#S")).is_err());
}

#[test]
fn test_07_multiple_robots() {
    assert!(build_robots(&region("@@SS")).is_err());
}

#[test]
fn test_08_multiple_shelters() {
    assert!(build_robots(&region("S@S")).is_err());
}

#[test]
fn test_09_automaton_size() {
    assert_eq!(robot("@...S").size(), 5);
}

#[test]
fn test_10_automaton_cycle() {
    assert_eq!(robot("@.\n.S").size(), 4);
}

#[test]
fn test_11_move_right() {
    let r = robot("@S");
    assert_eq!(r.transitions[r.start][1], r.goal);
}

#[test]
fn test_12_move_left() {
    let r = robot("S@");
    assert_eq!(r.transitions[r.start][3], r.goal);
}

#[test]
fn test_13_move_down() {
    let r = robot("@\nS");
    assert_eq!(r.transitions[r.start][2], r.goal);
}

#[test]
fn test_14_move_up() {
    let r = robot("S\n@");
    assert_eq!(r.transitions[r.start][0], r.goal);
}

#[test]
fn test_15_blocked_up() {
    let r = robot("@S");
    assert_eq!(r.transitions[r.start][0], r.start);
}

#[test]
fn test_16_blocked_left() {
    let r = robot("@S");
    assert_eq!(r.transitions[r.start][3], r.start);
}

#[test]
fn test_17_blocked_down() {
    let r = robot("@S");
    assert_eq!(r.transitions[r.start][2], r.start);
}

#[test]
fn test_18_blocked_right() {
    let r = robot("S@");
    assert_eq!(r.transitions[r.start][1], r.start);
}

#[test]
fn test_19_blocked_crystal() {
    let r = robot("@#\n.S");
    assert_eq!(r.transitions[r.start][1], r.start);
}

#[test]
fn test_20_leave_shelter() {
    let r = robot("@S");
    assert_eq!(r.transitions[r.goal][3], r.start);
}

#[test]
fn test_21_reverse_right() {
    let r = robot("@S");
    assert!(r.reverse[r.goal][1].contains(&r.start));
}

#[test]
fn test_22_reverse_left() {
    let r = robot("S@");
    assert!(r.reverse[r.goal][3].contains(&r.start));
}

#[test]
fn test_23_reverse_down() {
    let r = robot("@\nS");
    assert!(r.reverse[r.goal][2].contains(&r.start));
}

#[test]
fn test_24_reverse_up() {
    let r = robot("S\n@");
    assert!(r.reverse[r.goal][0].contains(&r.start));
}

#[test]
fn test_25_reverse_self_loop() {
    let r = robot("@S");
    assert!(r.reverse[r.start][0].contains(&r.start));
}

#[test]
fn test_26_reverse_two_predecessors() {
    let r = robot("@S");
    assert_eq!(r.reverse[r.goal][1].len(), 2);
}

#[test]
fn test_27_reverse_no_predecessor() {
    let r = robot("@S");
    assert!(r.reverse[r.start][1].is_empty());
}

#[test]
fn test_28_reverse_consistency() {
    let r = robot("@..\n.#.\n..S");

    for (source, targets) in r.transitions.iter().enumerate() {
        for (direction, &target) in targets.iter().enumerate() {
            assert!(r.reverse[target][direction].contains(&source));
        }
    }
}

#[test]
fn test_29_reverse_edge_count() {
    let r = robot("@...S");

    let count: usize = r.reverse.iter().flatten().map(Vec::len).sum();

    assert_eq!(count, r.size() * 4);
}

#[test]
fn test_30_reverse_max_predecessors() {
    let r = robot("@..\n...\n..S");

    assert!(r.reverse.iter().flatten().all(|sources| sources.len() <= 2));
}

#[test]
fn test_31_all_move_right() {
    let group = robots("@S#@S");

    assert_eq!(
        broadcast_move(&initial_state(&group), &group, 1),
        goal_state(&group)
    );
}

#[test]
fn test_32_all_move_left() {
    let group = robots("S@#S@");

    assert_eq!(
        broadcast_move(&initial_state(&group), &group, 3),
        goal_state(&group)
    );
}

#[test]
fn test_33_all_move_down() {
    let group = robots("@#@\nS#S");

    assert_eq!(
        broadcast_move(&initial_state(&group), &group, 2),
        goal_state(&group)
    );
}

#[test]
fn test_34_all_move_up() {
    let group = robots("S#S\n@#@");

    assert_eq!(
        broadcast_move(&initial_state(&group), &group, 0),
        goal_state(&group)
    );
}

#[test]
fn test_35_one_robot_blocked() {
    let group = robots("@S#S@");

    let next = broadcast_move(&initial_state(&group), &group, 1);

    assert_eq!(next[0], group[0].goal);
    assert_eq!(next[1], group[1].start);
}

#[test]
fn test_36_all_robots_blocked() {
    let group = robots("@S#@S");
    let start = initial_state(&group);

    assert_eq!(broadcast_move(&start, &group, 0), start);
}

#[test]
fn test_37_wait_in_shelter() {
    let group = robots("@S#@..S");

    assert_eq!(simulate(&group, "RRR"), goal_state(&group));
}

#[test]
fn test_38_leave_shelter_collective() {
    let group = robots("@S#@S");

    assert_eq!(simulate(&group, "RL"), initial_state(&group));
}

#[test]
fn test_39_empty_group() {
    assert!(broadcast_move(&[], &[], 0).is_empty());
}

#[test]
fn test_40_group_size() {
    let group = robots("@S#@S#@S");

    assert_eq!(broadcast_move(&initial_state(&group), &group, 1).len(), 3);
}

#[test]
fn test_41_individual_goal_distance() {
    let r = robot("@S");
    assert_eq!(r.distances[r.goal], 0);
}

#[test]
fn test_42_individual_start_distance() {
    let r = robot("@...S");
    assert_eq!(r.distances[r.start], 4);
}

#[test]
fn test_43_individual_detour() {
    let r = robot("@#S\n.#.\n...");
    assert_eq!(r.distances[r.start], 6);
}

#[test]
fn test_44_pair_table_size() {
    let group = robots("@S#@..S");

    assert_eq!(pair_distances(&group[0], &group[1]).unwrap().len(), 8);
}

#[test]
fn test_45_pair_goal_distance() {
    let group = robots("@S#@S");

    let distances = pair_distances(&group[0], &group[1]).unwrap();

    let goal = group[0].goal * group[1].size() + group[1].goal;

    assert_eq!(distances[goal], 0);
}

#[test]
fn test_46_pair_same_direction() {
    assert_eq!(pair_minimum("@S#@S"), 1);
}

#[test]
fn test_47_pair_different_lengths() {
    assert_eq!(pair_minimum("@S#@..S"), 3);
}

#[test]
fn test_48_pair_impossible() {
    assert_eq!(pair_minimum("@S#S@"), INF);
}

#[test]
fn test_49_pair_matches_bfs() {
    let group = robots("@.#.@\n.S#S.");

    let distances = pair_distances(&group[0], &group[1]).unwrap();

    let expected = exhaustive_bfs(&group).unwrap_or(INF);

    assert_eq!(distances[0], expected);
}

#[test]
fn test_50_pair_count() {
    let group = robots("@S#@S#@S#@S");

    assert_eq!(build_patterns(&group).unwrap().len(), 6);
}

#[test]
fn test_51_empty_heuristic() {
    assert_eq!(heuristic(&[], &[], &[]), 0);
}

#[test]
fn test_52_single_heuristic() {
    let group = robots("@...S");

    assert_eq!(heuristic(&initial_state(&group), &group, &[]), 4);
}

#[test]
fn test_53_maximum_individual() {
    let group = robots("@S#@..S");

    assert_eq!(heuristic(&initial_state(&group), &group, &[]), 3);
}

#[test]
fn test_54_goal_heuristic() {
    let group = robots("@S#@S#@S");
    let patterns = build_patterns(&group).unwrap();

    assert_eq!(heuristic(&goal_state(&group), &group, &patterns), 0);
}

#[test]
fn test_55_exact_pair_heuristic() {
    let group = robots("@S#@..S");
    let patterns = build_patterns(&group).unwrap();

    assert_eq!(heuristic(&initial_state(&group), &group, &patterns), 3);
}

#[test]
fn test_56_impossible_heuristic() {
    let group = robots("@S#S@");
    let patterns = build_patterns(&group).unwrap();

    assert_eq!(heuristic(&initial_state(&group), &group, &patterns), INF);
}

#[test]
fn test_57_pair_dominates_individual() {
    let group = robots("@.#.@\n.S#S.");
    let start = initial_state(&group);
    let patterns = build_patterns(&group).unwrap();

    assert!(heuristic(&start, &group, &patterns) >= heuristic(&start, &group, &[]));
}

#[test]
fn test_58_admissible_heuristic() {
    let maps = parse_input(EXAMPLE).unwrap();

    for map in &maps {
        let group = build_robots(map).unwrap();
        let patterns = build_patterns(&group).unwrap();

        assert!(
            heuristic(&initial_state(&group), &group, &patterns) <= exhaustive_bfs(&group).unwrap()
        );
    }
}

#[test]
fn test_59_consistent_heuristic() {
    let group = robots("@.#.@#@.\n.S#S.#.S");
    let patterns = build_patterns(&group).unwrap();

    for a in 0..group[0].size() {
        for b in 0..group[1].size() {
            for c in 0..group[2].size() {
                let state = vec![a, b, c];
                let h = heuristic(&state, &group, &patterns);

                for direction in 0..4 {
                    let next = broadcast_move(&state, &group, direction);

                    let next_h = heuristic(&next, &group, &patterns);

                    assert!(h <= next_h.saturating_add(1));
                }
            }
        }
    }
}

#[test]
fn test_60_example_heuristic() {
    let maps = parse_input(EXAMPLE).unwrap();
    let group = build_robots(&maps[0]).unwrap();
    let patterns = build_patterns(&group).unwrap();

    assert_eq!(heuristic(&initial_state(&group), &group, &patterns), 21);
}

#[test]
fn test_61_empty_region() {
    assert_eq!(minimum("..."), 0);
}

#[test]
fn test_62_single_region() {
    assert_eq!(minimum("@...S"), 4);
}

#[test]
fn test_63_two_robot_region() {
    assert_eq!(minimum("@S#@..S"), 3);
}

#[test]
fn test_64_three_robot_region() {
    assert_eq!(minimum("@S#@S#@S"), 1);
}

#[test]
fn test_65_four_robot_region() {
    assert_eq!(minimum("@S#@S#@S#@S"), 1);
}

#[test]
fn test_66_impossible_region() {
    assert!(solve_region(&region("@S#S@")).is_err());
}

#[test]
fn test_67_astar_bfs_three_robots() {
    let map = region("@.#.@#@.\n.S#S.#.S");
    let group = build_robots(&map).unwrap();

    assert_eq!(
        solve_region(&map).ok().map(|r| r.distance),
        exhaustive_bfs(&group)
    );
}

#[test]
fn test_68_astar_bfs_four_robots() {
    let map = region("@.#.@#@.#.@\n.S#S.#.S#S.");
    let group = build_robots(&map).unwrap();

    assert_eq!(
        solve_region(&map).ok().map(|r| r.distance),
        exhaustive_bfs(&group)
    );
}

#[test]
fn test_69_astar_all_examples() {
    for map in parse_input(EXAMPLE).unwrap() {
        let group = build_robots(&map).unwrap();

        assert_eq!(
            solve_region(&map).unwrap().distance,
            exhaustive_bfs(&group).unwrap()
        );
    }
}

#[test]
fn test_70_astar_priority_order() {
    let mut queue = BinaryHeap::new();

    queue.push(SearchNode {
        state: vec![0],
        g: 1,
        f: 8,
    });

    queue.push(SearchNode {
        state: vec![1],
        g: 2,
        f: 6,
    });

    queue.push(SearchNode {
        state: vec![2],
        g: 4,
        f: 6,
    });

    assert_eq!(queue.pop().unwrap().state, vec![2]);
    assert_eq!(queue.pop().unwrap().state, vec![1]);
    assert_eq!(queue.pop().unwrap().state, vec![0]);
}

#[test]
fn test_71_official_sequence_1() {
    let maps = parse_input(EXAMPLE).unwrap();
    let group = build_robots(&maps[0]).unwrap();

    let commands = "RRRRDLLLLDDDDRRUURRDD";

    assert_eq!(commands.len(), 21);

    assert_eq!(simulate(&group, commands), goal_state(&group));
}

#[test]
fn test_72_official_sequence_2() {
    let maps = parse_input(EXAMPLE).unwrap();
    let group = build_robots(&maps[1]).unwrap();

    let commands = "DDRRRRDDLLDRDRRR";

    assert_eq!(commands.len(), 16);

    assert_eq!(simulate(&group, commands), goal_state(&group));
}

#[test]
fn test_73_official_sequence_3() {
    let maps = parse_input(EXAMPLE).unwrap();
    let group = build_robots(&maps[2]).unwrap();

    let commands = "RRRLDLLDDDDRRDDRRRRUULLLUURRRRDDDD";

    assert_eq!(commands.len(), 34);

    assert_eq!(simulate(&group, commands), goal_state(&group));
}

#[test]
fn test_74_simulation_wait_and_leave() {
    let group = robots("@S#@..S");

    assert_eq!(simulate(&group, "RRR"), goal_state(&group));

    assert_ne!(simulate(&group, "RRRL"), goal_state(&group));

    assert_eq!(simulate(&group, "RRRLR"), goal_state(&group));
}

#[test]
fn test_75_simulation_blocked_commands() {
    let group = robots("@S#@S");

    assert_eq!(simulate(&group, "UUUDDDLL"), initial_state(&group));

    assert_eq!(simulate(&group, "UUUDDDLLRR"), goal_state(&group));
}

#[test]
fn test_76_example_regional_minimums() {
    let results: Vec<_> = parse_input(EXAMPLE)
        .unwrap()
        .iter()
        .map(|map| solve_region(map).unwrap().distance)
        .collect();

    assert_eq!(results, vec![21, 16, 34]);
}

#[test]
fn test_77_example_product() {
    assert_eq!(solve(EXAMPLE).unwrap(), 11_424);
}

#[test]
fn test_78_personal_regional_minimums() {
    let results: Vec<_> = parse_input(PERSONAL)
        .unwrap()
        .iter()
        .map(|map| solve_region(map).unwrap().distance)
        .collect();

    assert_eq!(results, vec![31, 28, 32, 72, 475]);
}

#[test]
fn test_79_personal_product() {
    assert_eq!(solve(PERSONAL).unwrap(), 949_939_200);
}

#[test]
fn test_80_personal_pattern_entries() {
    let maps = parse_input(PERSONAL).unwrap();
    let mut entries = 0;

    for map in &maps {
        let group = build_robots(map).unwrap();

        for first in 0..group.len() {
            for second in first + 1..group.len() {
                entries += group[first].size() * group[second].size();
            }
        }
    }

    assert_eq!(entries, 1_407_638);
}

#[test]
#[ignore]
fn diagnostic_personal_broadcast() {
    let maps = parse_input(PERSONAL).unwrap();

    let mut total_entries = 0;
    let mut total_expanded = 0;
    let mut total_discovered = 0;

    let started = Instant::now();

    for (index, map) in maps.iter().enumerate() {
        let region_started = Instant::now();
        let result = solve_region(map).unwrap();

        println!();
        println!("=== REGION {} ===", index + 1);
        println!("Minimum          : {}", result.distance);
        println!("Etats explores   : {}", result.expanded);
        println!("Etats decouverts : {}", result.discovered);
        println!("Entrees PDB      : {}", result.pattern_entries);
        println!("Temps            : {:?}", region_started.elapsed());

        total_entries += result.pattern_entries;
        total_expanded += result.expanded;
        total_discovered += result.discovered;
    }

    println!();
    println!("=== BILAN GLOBAL ===");
    println!("Entrees PDB      : {total_entries}");
    println!("Etats explores   : {total_expanded}");
    println!("Etats decouverts : {total_discovered}");
    println!("Temps total      : {:?}", started.elapsed());

    assert_eq!(total_entries, 1_407_638);
}
