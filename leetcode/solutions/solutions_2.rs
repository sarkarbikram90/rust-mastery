impl Solution {
    pub fn max_profit(prices: Vec<i32>) -> i32 {
        if prices.is_empty() {
            return 0;
        }

        let mut minimum_price = prices[0];
        let mut maximum_profit = 0;

        for &price in &prices {
            minimum_price = minimum_price.min(price);

            let profit = price - minimum_price;
            maximum_profit = maximum_profit.max(profit);
        }

        maximum_profit
    }
}