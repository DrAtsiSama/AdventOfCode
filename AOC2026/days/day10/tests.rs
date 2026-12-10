use super::*;

const EXAMPLE: &str = include_str!("example.txt");
const PERSONAL: &str = include_str!("input.txt");

fn position(x: usize, y: usize) -> Position {
    Position { x, y }
}

fn region(input: &str) -> Region {
    let regions = parse_input(input).unwrap();

    assert_eq!(regions.len(), 1);

    regions.into_iter().next().unwrap()
}

fn distance(input: &str, start: (usize, usize), target: (usize, usize)) -> Option<usize> {
    shortest_distance(
        &region(input),
        position(start.0, start.1),
        position(target.0, target.1),
    )
}

// ============================================================
// 01-10 : Parsing
// ============================================================

#[test]
fn test_01_parse_single_region() {
    assert_eq!(parse_input("@S").unwrap().len(), 1);
}

#[test]
fn test_02_parse_two_regions() {
    assert_eq!(parse_input("@S\n\n@S").unwrap().len(), 2);
}

#[test]
fn test_03_parse_multiple_empty_lines() {
    assert_eq!(parse_input("@S\n\n\n\n@S").unwrap().len(), 2);
}

#[test]
fn test_04_parse_leading_empty_lines() {
    assert_eq!(parse_input("\n\n@S").unwrap().len(), 1);
}

#[test]
fn test_05_parse_trailing_empty_lines() {
    assert_eq!(parse_input("@S\n\n").unwrap().len(), 1);
}

#[test]
fn test_06_parse_crlf() {
    assert_eq!(parse_input("@S\r\n##\r\n\r\n@S\r\n").unwrap().len(), 2);
}

#[test]
fn test_07_parse_whitespace_separator() {
    assert_eq!(parse_input("@S\n   \n@S").unwrap().len(), 2);
}

#[test]
fn test_08_parse_dimensions() {
    let map = region("####\n#@S#\n####");

    assert_eq!(map.width, 4);
    assert_eq!(map.height, 3);
}

#[test]
fn test_09_parse_robot_positions() {
    let map = region("@#@");

    assert_eq!(map.robots, vec![position(0, 0), position(2, 0)]);
}

#[test]
fn test_10_parse_shelter_positions() {
    let map = region("S#S");

    assert_eq!(map.shelters, vec![position(0, 0), position(2, 0)]);
}

// ============================================================
// 11-20 : Validation
// ============================================================

#[test]
fn test_11_empty_input() {
    assert!(parse_input("").is_err());
}

#[test]
fn test_12_whitespace_input() {
    assert!(parse_input(" \n\t\n").is_err());
}

#[test]
fn test_13_empty_region() {
    assert!(parse_region(&[]).is_err());
}

#[test]
fn test_14_zero_width() {
    assert!(parse_region(&[""]).is_err());
}

#[test]
fn test_15_short_row() {
    assert!(parse_input("@S\n#").is_err());
}

#[test]
fn test_16_long_row() {
    assert!(parse_input("@S\n###").is_err());
}

#[test]
fn test_17_invalid_symbol() {
    assert!(parse_input("@XS").is_err());
}

#[test]
fn test_18_invalid_lowercase() {
    assert!(parse_input("@s").is_err());
}

#[test]
fn test_19_invalid_space_inside_region() {
    assert!(parse_input("@ S").is_err());
}

#[test]
fn test_20_valid_symbols() {
    assert!(parse_input("@.S#").is_ok());
}

// ============================================================
// 21-30 : Voisinage
// ============================================================

#[test]
fn test_21_path_accessible() {
    assert!(is_accessible(&region("."), position(0, 0)));
}

#[test]
fn test_22_robot_accessible() {
    assert!(is_accessible(&region("@"), position(0, 0)));
}

#[test]
fn test_23_shelter_accessible() {
    assert!(is_accessible(&region("S"), position(0, 0)));
}

#[test]
fn test_24_crystal_inaccessible() {
    assert!(!is_accessible(&region("#"), position(0, 0)));
}

#[test]
fn test_25_outside_horizontal() {
    assert!(!is_accessible(&region("."), position(1, 0)));
}

#[test]
fn test_26_outside_vertical() {
    assert!(!is_accessible(&region("."), position(0, 1)));
}

#[test]
fn test_27_four_neighbors() {
    let map = region("...\n...\n...");

    assert_eq!(neighbors(&map, position(1, 1)).len(), 4);
}

#[test]
fn test_28_corner_neighbors() {
    let map = region("..\n..");

    assert_eq!(neighbors(&map, position(0, 0)).len(), 2);
}

#[test]
fn test_29_blocked_neighbors() {
    let map = region("###\n#@#\n###");

    assert!(neighbors(&map, position(1, 1)).is_empty());
}

#[test]
fn test_30_no_diagonal_neighbor() {
    let map = region("@#\n#S");

    assert!(neighbors(&map, position(0, 0)).is_empty());
}

// ============================================================
// 31-40 : Composantes connexes
// ============================================================

#[test]
fn test_31_single_component() {
    assert_eq!(find_components(&region("@..S")).len(), 1);
}

#[test]
fn test_32_two_components() {
    assert_eq!(find_components(&region("@S#@S")).len(), 2);
}

#[test]
fn test_33_three_components() {
    assert_eq!(find_components(&region(".#.#.")).len(), 3);
}

#[test]
fn test_34_no_accessible_component() {
    assert!(find_components(&region("###")).is_empty());
}

#[test]
fn test_35_component_vertices() {
    let components = find_components(&region("@..S"));

    assert_eq!(components[0].vertices, 4);
}

#[test]
fn test_36_component_edges() {
    let components = find_components(&region("@..S"));

    assert_eq!(components[0].edges, 3);
}

#[test]
fn test_37_component_cycle() {
    let components = find_components(&region("@.\n.S"));

    assert_eq!(components[0].vertices, 4);
    assert_eq!(components[0].edges, 4);
}

#[test]
fn test_38_component_robot() {
    let components = find_components(&region("@..S"));

    assert_eq!(components[0].robots, vec![position(0, 0)]);
}

#[test]
fn test_39_component_shelter() {
    let components = find_components(&region("@..S"));

    assert_eq!(components[0].shelters, vec![position(3, 0)]);
}

#[test]
fn test_40_component_multiple_robots() {
    let components = find_components(&region("@@SS"));

    assert_eq!(components[0].robots.len(), 2);
    assert_eq!(components[0].shelters.len(), 2);
}

// ============================================================
// 41-50 : Distances BFS
// ============================================================

#[test]
fn test_41_distance_zero() {
    assert_eq!(distance("@S", (0, 0), (0, 0)), Some(0));
}

#[test]
fn test_42_distance_adjacent() {
    assert_eq!(distance("@S", (0, 0), (1, 0)), Some(1));
}

#[test]
fn test_43_distance_horizontal() {
    assert_eq!(distance("@...S", (0, 0), (4, 0)), Some(4));
}

#[test]
fn test_44_distance_vertical() {
    assert_eq!(distance("@\n.\n.\nS", (0, 0), (0, 3)), Some(3));
}

#[test]
fn test_45_distance_turn() {
    assert_eq!(distance("@.\n#S", (0, 0), (1, 1)), Some(2));
}

#[test]
fn test_46_distance_detour() {
    assert_eq!(distance("@#S\n.#.\n...", (0, 0), (2, 0)), Some(6));
}

#[test]
fn test_47_distance_with_cycle() {
    assert_eq!(distance("@..\n...\n..S", (0, 0), (2, 2)), Some(4));
}

#[test]
fn test_48_distance_unreachable() {
    assert_eq!(distance("@#S", (0, 0), (2, 0)), None);
}

#[test]
fn test_49_distance_blocked_target() {
    assert_eq!(distance("@#", (0, 0), (1, 0)), None);
}

#[test]
fn test_50_distance_outside_target() {
    assert_eq!(distance("@S", (0, 0), (2, 0)), None);
}

// ============================================================
// 51-60 : Minimums regionaux
// ============================================================

#[test]
fn test_51_minimum_single_robot() {
    assert_eq!(minimum_instructions(&region("@..S")).unwrap(), 3);
}

#[test]
fn test_52_minimum_two_robots() {
    assert_eq!(minimum_instructions(&region("@S#@..S")).unwrap(), 4);
}

#[test]
fn test_53_minimum_three_robots() {
    assert_eq!(minimum_instructions(&region("@S#@.S#@..S")).unwrap(), 6);
}

#[test]
fn test_54_minimum_no_robot() {
    assert_eq!(minimum_instructions(&region("...S")).unwrap(), 0);
}

#[test]
fn test_55_minimum_no_accessible_cell() {
    assert_eq!(minimum_instructions(&region("###")).unwrap(), 0);
}

#[test]
fn test_56_minimum_insufficient_shelters() {
    assert!(minimum_instructions(&region("@..")).is_err());
}

#[test]
fn test_57_minimum_unreachable_shelter() {
    assert!(minimum_instructions(&region("@#S")).is_err());
}

#[test]
fn test_58_minimum_nearest_shelter() {
    assert_eq!(minimum_instructions(&region("S@...S")).unwrap(), 1);
}

#[test]
fn test_59_minimum_multiple_robots_same_component() {
    assert!(minimum_instructions(&region("@@SS")).is_err());
}

#[test]
fn test_60_minimum_ignore_empty_component() {
    assert_eq!(minimum_instructions(&region("@..S#...")).unwrap(), 3);
}

// ============================================================
// 61-65 : Produit final
// ============================================================

#[test]
fn test_61_product_single_value() {
    assert_eq!(multiply_minimums(&[28]).unwrap(), 28);
}

#[test]
fn test_62_product_multiple_values() {
    assert_eq!(multiply_minimums(&[28, 36, 48]).unwrap(), 48_384);
}

#[test]
fn test_63_product_zero() {
    assert_eq!(multiply_minimums(&[28, 0, 48]).unwrap(), 0);
}

#[test]
fn test_64_product_over_u32() {
    assert_eq!(multiply_minimums(&[65_536, 65_536]).unwrap(), 4_294_967_296);
}

#[test]
fn test_65_product_overflow() {
    assert!(multiply_minimums(&[u128::MAX, 2]).is_err());
}

// ============================================================
// 66-70 : Donnees officielles et personnelles
// ============================================================

#[test]
fn test_66_example_region_minimums() {
    let regions = parse_input(EXAMPLE).unwrap();

    let minimums: Vec<_> = regions
        .iter()
        .map(|map| minimum_instructions(map).unwrap())
        .collect();

    assert_eq!(minimums, vec![28, 36, 48]);
}

#[test]
fn test_67_example_product() {
    assert_eq!(solve_part1_v1(EXAMPLE).unwrap(), 48_384);
}

#[test]
fn test_68_personal_region_minimums() {
    let regions = parse_input(PERSONAL).unwrap();

    let minimums: Vec<_> = regions
        .iter()
        .map(|map| minimum_instructions(map).unwrap())
        .collect();

    assert_eq!(minimums, vec![52, 124, 72, 140, 696]);
}

#[test]
fn test_69_personal_independent_trees() {
    let regions = parse_input(PERSONAL).unwrap();

    let mut component_count = 0;
    let mut vertex_count = 0;

    for map in &regions {
        for component in find_components(map) {
            assert_eq!(component.robots.len(), 1);
            assert_eq!(component.shelters.len(), 1);

            assert_eq!(component.edges + 1, component.vertices);

            component_count += 1;
            vertex_count += component.vertices;
        }
    }

    assert_eq!(regions.len(), 5);
    assert_eq!(component_count, 26);
    assert_eq!(vertex_count, 3_166);
}

#[test]
fn test_70_personal_product() {
    assert_eq!(solve_part1_v1(PERSONAL).unwrap(), 45_237_104_640);

    assert_eq!(part1(PERSONAL).unwrap(), "45237104640");
}
