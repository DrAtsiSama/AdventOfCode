use super::{optimized, recursive};

const EXAMPLE: &str = include_str!("example.txt");
const PERSONAL: &str = include_str!("input.txt");

const EXAMPLE_DISTANCES: [u128; 9] = [
    40, 222, 1168, 6006, 30520, 154062, 774688, 3886566, 19472200,
];

const PERSONAL_DISTANCES: [u128; 9] = [
    1294,
    40770,
    1246900,
    38099454,
    1164316338,
    35575001850,
    1086935277380,
    33209253830054,
    1014643972861384,
];

macro_rules! depth_test {
    ($name:ident, $version:expr, $input:expr, $depth:expr, $expected:expr) => {
        #[test]
        fn $name() {
            assert_eq!(
                optimized::solve_depth($input, $version, $depth,).unwrap(),
                $expected,
            );
        }
    };
}

// Version 2
depth_test!(v2_example_0, 2, EXAMPLE, 0, EXAMPLE_DISTANCES[0]);
depth_test!(v2_example_1, 2, EXAMPLE, 1, EXAMPLE_DISTANCES[1]);
depth_test!(v2_example_2, 2, EXAMPLE, 2, EXAMPLE_DISTANCES[2]);
depth_test!(v2_example_3, 2, EXAMPLE, 3, EXAMPLE_DISTANCES[3]);
depth_test!(v2_example_4, 2, EXAMPLE, 4, EXAMPLE_DISTANCES[4]);
depth_test!(v2_example_5, 2, EXAMPLE, 5, EXAMPLE_DISTANCES[5]);
depth_test!(v2_example_6, 2, EXAMPLE, 6, EXAMPLE_DISTANCES[6]);
depth_test!(v2_example_7, 2, EXAMPLE, 7, EXAMPLE_DISTANCES[7]);
depth_test!(v2_example_8, 2, EXAMPLE, 8, EXAMPLE_DISTANCES[8]);
depth_test!(v2_personal_0, 2, PERSONAL, 0, PERSONAL_DISTANCES[0]);
depth_test!(v2_personal_1, 2, PERSONAL, 1, PERSONAL_DISTANCES[1]);
depth_test!(v2_personal_2, 2, PERSONAL, 2, PERSONAL_DISTANCES[2]);
depth_test!(v2_personal_3, 2, PERSONAL, 3, PERSONAL_DISTANCES[3]);
depth_test!(v2_personal_4, 2, PERSONAL, 4, PERSONAL_DISTANCES[4]);
depth_test!(v2_personal_5, 2, PERSONAL, 5, PERSONAL_DISTANCES[5]);
depth_test!(v2_personal_6, 2, PERSONAL, 6, PERSONAL_DISTANCES[6]);
depth_test!(v2_personal_7, 2, PERSONAL, 7, PERSONAL_DISTANCES[7]);
depth_test!(v2_personal_8, 2, PERSONAL, 8, PERSONAL_DISTANCES[8]);

// Version 3
depth_test!(v3_example_0, 3, EXAMPLE, 0, EXAMPLE_DISTANCES[0]);
depth_test!(v3_example_1, 3, EXAMPLE, 1, EXAMPLE_DISTANCES[1]);
depth_test!(v3_example_2, 3, EXAMPLE, 2, EXAMPLE_DISTANCES[2]);
depth_test!(v3_example_3, 3, EXAMPLE, 3, EXAMPLE_DISTANCES[3]);
depth_test!(v3_example_4, 3, EXAMPLE, 4, EXAMPLE_DISTANCES[4]);
depth_test!(v3_example_5, 3, EXAMPLE, 5, EXAMPLE_DISTANCES[5]);
depth_test!(v3_example_6, 3, EXAMPLE, 6, EXAMPLE_DISTANCES[6]);
depth_test!(v3_example_7, 3, EXAMPLE, 7, EXAMPLE_DISTANCES[7]);
depth_test!(v3_example_8, 3, EXAMPLE, 8, EXAMPLE_DISTANCES[8]);
depth_test!(v3_personal_0, 3, PERSONAL, 0, PERSONAL_DISTANCES[0]);
depth_test!(v3_personal_1, 3, PERSONAL, 1, PERSONAL_DISTANCES[1]);
depth_test!(v3_personal_2, 3, PERSONAL, 2, PERSONAL_DISTANCES[2]);
depth_test!(v3_personal_3, 3, PERSONAL, 3, PERSONAL_DISTANCES[3]);
depth_test!(v3_personal_4, 3, PERSONAL, 4, PERSONAL_DISTANCES[4]);
depth_test!(v3_personal_5, 3, PERSONAL, 5, PERSONAL_DISTANCES[5]);
depth_test!(v3_personal_6, 3, PERSONAL, 6, PERSONAL_DISTANCES[6]);
depth_test!(v3_personal_7, 3, PERSONAL, 7, PERSONAL_DISTANCES[7]);
depth_test!(v3_personal_8, 3, PERSONAL, 8, PERSONAL_DISTANCES[8]);

// Version 4
depth_test!(v4_example_0, 4, EXAMPLE, 0, EXAMPLE_DISTANCES[0]);
depth_test!(v4_example_1, 4, EXAMPLE, 1, EXAMPLE_DISTANCES[1]);
depth_test!(v4_example_2, 4, EXAMPLE, 2, EXAMPLE_DISTANCES[2]);
depth_test!(v4_example_3, 4, EXAMPLE, 3, EXAMPLE_DISTANCES[3]);
depth_test!(v4_example_4, 4, EXAMPLE, 4, EXAMPLE_DISTANCES[4]);
depth_test!(v4_example_5, 4, EXAMPLE, 5, EXAMPLE_DISTANCES[5]);
depth_test!(v4_example_6, 4, EXAMPLE, 6, EXAMPLE_DISTANCES[6]);
depth_test!(v4_example_7, 4, EXAMPLE, 7, EXAMPLE_DISTANCES[7]);
depth_test!(v4_example_8, 4, EXAMPLE, 8, EXAMPLE_DISTANCES[8]);
depth_test!(v4_personal_0, 4, PERSONAL, 0, PERSONAL_DISTANCES[0]);
depth_test!(v4_personal_1, 4, PERSONAL, 1, PERSONAL_DISTANCES[1]);
depth_test!(v4_personal_2, 4, PERSONAL, 2, PERSONAL_DISTANCES[2]);
depth_test!(v4_personal_3, 4, PERSONAL, 3, PERSONAL_DISTANCES[3]);
depth_test!(v4_personal_4, 4, PERSONAL, 4, PERSONAL_DISTANCES[4]);
depth_test!(v4_personal_5, 4, PERSONAL, 5, PERSONAL_DISTANCES[5]);
depth_test!(v4_personal_6, 4, PERSONAL, 6, PERSONAL_DISTANCES[6]);
depth_test!(v4_personal_7, 4, PERSONAL, 7, PERSONAL_DISTANCES[7]);
depth_test!(v4_personal_8, 4, PERSONAL, 8, PERSONAL_DISTANCES[8]);

// Version 5
depth_test!(v5_example_0, 5, EXAMPLE, 0, EXAMPLE_DISTANCES[0]);
depth_test!(v5_example_1, 5, EXAMPLE, 1, EXAMPLE_DISTANCES[1]);
depth_test!(v5_example_2, 5, EXAMPLE, 2, EXAMPLE_DISTANCES[2]);
depth_test!(v5_example_3, 5, EXAMPLE, 3, EXAMPLE_DISTANCES[3]);
depth_test!(v5_example_4, 5, EXAMPLE, 4, EXAMPLE_DISTANCES[4]);
depth_test!(v5_example_5, 5, EXAMPLE, 5, EXAMPLE_DISTANCES[5]);
depth_test!(v5_example_6, 5, EXAMPLE, 6, EXAMPLE_DISTANCES[6]);
depth_test!(v5_example_7, 5, EXAMPLE, 7, EXAMPLE_DISTANCES[7]);
depth_test!(v5_example_8, 5, EXAMPLE, 8, EXAMPLE_DISTANCES[8]);
depth_test!(v5_personal_0, 5, PERSONAL, 0, PERSONAL_DISTANCES[0]);
depth_test!(v5_personal_1, 5, PERSONAL, 1, PERSONAL_DISTANCES[1]);
depth_test!(v5_personal_2, 5, PERSONAL, 2, PERSONAL_DISTANCES[2]);
depth_test!(v5_personal_3, 5, PERSONAL, 3, PERSONAL_DISTANCES[3]);
depth_test!(v5_personal_4, 5, PERSONAL, 4, PERSONAL_DISTANCES[4]);
depth_test!(v5_personal_5, 5, PERSONAL, 5, PERSONAL_DISTANCES[5]);
depth_test!(v5_personal_6, 5, PERSONAL, 6, PERSONAL_DISTANCES[6]);
depth_test!(v5_personal_7, 5, PERSONAL, 7, PERSONAL_DISTANCES[7]);
depth_test!(v5_personal_8, 5, PERSONAL, 8, PERSONAL_DISTANCES[8]);

fn compare_all(input: &str, depth: usize) {
    let expected = recursive::solve(input, depth).unwrap();

    for version in 2..=5 {
        assert_eq!(
            optimized::solve_depth(input, version, depth).unwrap(),
            expected,
            "Version {version}, profondeur {depth}",
        );
    }
}

#[test]
fn fallback_even_size() {
    compare_all("Room \"T\":\nTT\nTT\n\n..\n..", 1);
}

#[test]
fn fallback_multiple_boundary_ports() {
    compare_all("Room \"T\":\nTTT\nTTT\nTTT\n\n...\n...\n...", 1);
}

#[test]
fn fallback_noncentered_ports() {
    compare_all("Room \"T\":\nTTT\nTTT\nTTT\n\n...\n###\n###", 1);
}

#[test]
fn fallback_no_crossing() {
    let input = "Room \"T\":\nTTT\nTTT\nTTT\n\n###\n#.#\n###";

    for version in 2..=5 {
        assert!(optimized::solve_depth(input, version, 0).is_err());
    }
}

#[test]
fn centered_crossing() {
    compare_all("Room \"T\":\nTTT\nTTT\nTTT\n\n###\n...\n###", 3);
}

#[test]
fn optimized_invalid_input() {
    for version in 2..=5 {
        assert!(optimized::solve("", version).is_err());
    }
}
