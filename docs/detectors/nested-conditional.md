# Nested Conditional (ESA021)

Flags a conditional inside another conditional, and an `if` that only filters an iteration. Ruby only.

## What it flags

A conditional is an `if`, `unless`, `case`, `case ... in`, a modifier `if` or `unless`, or a ternary.

| Code | Severity |
| --- | --- |
| A conditional in a branch of another, within one method | medium |
| An `if` or `unless` without `else` that is the whole body of an iterating block | low |
| A leading `next if` or `next unless` in an iterating block | low |

Only the second level of a nest is reported. An `elsif` is the same level as its `if`. The condition of an `if`, and the subject of a `case`, are not inside it. Blocks and loops add no level.

The iterating methods are `each`, `each_with_index`, `each_with_object`, `each_entry`, `each_key`, `each_value`, `each_pair`, `reverse_each`, `find_each`, `map`, `flat_map`, and `collect`. The advice is `select` or `reject`; for `map`, `flat_map`, and `collect` it is `filter_map`, which also drops `false` and `nil` results; for `find_each` it is to move the condition into the query.

## Example

```ruby
# flagged: a condition inside a condition
if account
  notify(account) if account.active?
end

# flagged: the `if` only skips items
orders.each { |order| pay(order) if order.due? }

# clean
return unless account

orders.select(&:due?).each { |order| pay(order) }
```

## What it does not flag

- An `if` with an `else` inside a block, or one that follows other work in the block.
- A condition that assigns, such as `if (match = line.match(PATTERN))`.
- A block of a method that does not iterate, such as `transaction do`.

## Configuration

On by default. Switch it off with `--disable nested-conditional`, or with `energyStateAnalyzer.nestedConditional.enabled` in VS Code.
