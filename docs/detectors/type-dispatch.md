# Type Dispatch (ESA022)

Flags a `case` or an `if` chain that picks a branch by type. Ruby only. Findings have low severity.

The reasoning is the "Case Statement" smell of [Ruby Science](https://github.com/thoughtbot/ruby-science): a new type means finding every such branch.

## What it flags

- A `case` whose `when` patterns name classes: `when Circle`.
- A `case` on `x.class`, `x.type`, or `x.kind`.
- An `if`/`elsif` chain that asks `is_a?`, `kind_of?`, `instance_of?`, or `x.kind ==` of the same receiver twice.

## Example

```ruby
# flagged
case shape
when Circle then area_of_circle(shape)
when Square then area_of_square(shape)
end

# clean: each shape answers for itself
shape.area
```

## What it does not flag

- A branch on core classes only, such as `when Hash` or `when Array`. A method can be added to them only by reopening them. A `case` that mixes them with other classes is flagged.
- `case ... in`, which is mostly used to take a value apart.
- A single type test.
- A constant written all in capitals, such as `when LIMIT`. A class named that way, such as `CSV`, is missed.

## Configuration

On by default. Switch it off with `--disable type-dispatch`, or with `energyStateAnalyzer.typeDispatch.enabled` in VS Code.
