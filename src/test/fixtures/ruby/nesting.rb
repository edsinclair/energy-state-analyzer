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
