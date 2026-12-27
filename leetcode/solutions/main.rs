struct Solution;
include!("solutions_1.rs");
include!("solutions_2.rs");

fn main() {
    println!("{:?}", Solution::two_sum(vec![2, 7, 11, 15], 9));
    println!("{:?}", Solution::max_profit(vec![7, 1, 5, 3, 6, 4]));
}