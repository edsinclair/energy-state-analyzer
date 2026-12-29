# clean — one flat chain
def chain(a)
  if a == 1
    :one
  elsif a == 2
    :two
  else
    :many
  end
end

# flagged cognitive — decisions that compound with depth
def compounding(a, b)
  a.each do |x|
    if x
      b.each do |y|
        unless y
          while x < y
            x += 1 if y && x || b
          end
        end
      end
    elsif x.nil?
      next
    else
      a.clear
    end
  end
end
