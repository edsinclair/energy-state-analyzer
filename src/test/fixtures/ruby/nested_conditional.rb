# flagged nested-conditional — a condition inside a condition
def inside(a, b)
  if a
    go if b
  end
end

# flagged nested-conditional — an if that only filters
def filtering(orders)
  orders.each { |order| pay(order) if order.due? }
end

# clean — one level, and filtering already done
def flat(orders)
  return if orders.empty?

  orders.select(&:due?).each { |order| pay(order) }
end
