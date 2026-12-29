# clean — named by a constant, a default, a label, or a subscript
TIMEOUT = 30

class Named
  RETRIES = 7

  def labelled(a, width: 12)
    column(a, precision: 10, widths: [40, 60])
    a[3]
  end
end

# flagged magic — a bare number in a method
def bare(a)
  a * 37
end
