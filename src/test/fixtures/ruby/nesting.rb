# clean — four levels are allowed
def shallow(x)
  if x > 0
    if x > 1
      if x > 2
        if x > 3
          x
        end
      end
    end
  end
end

# flagged nesting — five conditionals
def deep_conditionals(x)
  if x > 0
    if x > 1
      if x > 2
        if x > 3
          if x > 4
            x
          end
        end
      end
    end
  end
end

# flagged nesting — every block nests
def deep_blocks(x)
  x.each do |a0|
    x.each do |a1|
      x.each do |a2|
        x.each do |a3|
          x.each do |a4|
            x
          end
        end
      end
    end
  end
end

# clean — a ternary adds no level
def ternary_at_depth(x)
  while x > 0
    while x > 1
      while x > 2
        while x > 3
          x ? 1 : 2
        end
      end
    end
  end
end

# clean — not flagged by nesting: an elsif chain is one level
def clean_elsif_chain(items)
  total = 0
  for item in items
    if item == 1
      total += 1
    elsif item == 2
      total += 2
    elsif item == 3
      total += 3
    elsif item == 4
      total += 4
    elsif item == 5
      total += 5
    elsif item == 6
      total += 6
    elsif item == 7
      total += 7
    end
  end
  total
end

# flagged — nesting (medium): an if inside an else block is a level
def flagged_nested_else(items)
  total = 0
  for item in items
    if item == 1
      total += 1
    else
      if item == 2
        total += 2
      else
        if item == 3
          total += 3
        else
          if item == 4
            total += 4
          end
        end
      end
    end
  end
  total
end
