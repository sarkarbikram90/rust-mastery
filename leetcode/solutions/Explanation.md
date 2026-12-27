# Solution Explanations

## Problem 1: Two Sum

- Create a hash map that stores each number already visited and its index.
- Iterate through the input numbers once, calculating the complement as `target - value`.
- Check whether the complement is already in the map. If it is, return the stored index and the current index.
- Insert the current number and its index only after checking for the complement. This lets the input `[3, 3]` match the two distinct elements instead of using one element twice.
- The algorithm runs in O(n) time and uses O(n) additional space, where n is the number of input values.

## Problem 2: Best Time to Buy and Sell Stock

- Track `minimum_price`, the lowest stock price seen while moving through the input.
- Track `maximum_profit`, initially set to `0`.
- For each price, update the minimum price before calculating the profit for that day.
- Calculate `profit = price - minimum_price`, then update `maximum_profit` if the profit is larger.
- Because the minimum is known before the current day, a sell is only considered after a valid earlier buy day.
- For `[7, 1, 5, 3, 6, 4]`, the minimum price becomes `1`, and the maximum profit is `6 - 1 = 5`.
- If prices decrease throughout the input, every calculated profit is negative or `0`, so the initial `maximum_profit` of `0` is returned.
- The solution makes one pass through the prices, so it runs in O(n) time and uses O(1) additional space.
