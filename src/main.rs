mod quicksort;

use quicksort::quicksort;

fn run_test(name: &str, mut input: Vec<i32>, expected: Vec<i32>) {
    quicksort(&mut input);
    if input == expected {
        println!("PASS: {}", name);
    } else {
        println!("FAIL: {} — got {:?}, expected {:?}", name, input, expected);
    }
}

fn main() {
    run_test("empty", vec![], vec![]);
    run_test("single", vec![42], vec![42]);
    run_test("already sorted", vec![1, 2, 3, 4, 5], vec![1, 2, 3, 4, 5]);
    run_test("reverse sorted", vec![5, 4, 3, 2, 1], vec![1, 2, 3, 4, 5]);
    run_test(
        "unsorted with duplicates",
        vec![3, 1, 4, 1, 5, 9, 2, 6, 5, 3],
        vec![1, 1, 2, 3, 3, 4, 5, 5, 6, 9],
    );
    run_test("all duplicates", vec![2, 2, 2, 2], vec![2, 2, 2, 2]);
    println!("Done.");
}
