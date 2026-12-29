# clean — symbols name themselves
def symbols(state)
  return 1 if state == :paid
  2 if state == :paid
end

# flagged magic — a string decided on twice
def compared(state)
  return 1 if state == "paid"
  2 if state != "paid"
end

# flagged magic — a repeated key
def keyed(row)
  row["kind"] + row["kind"]
end

# flagged magic — a repeated case pattern and membership value
def selected(state)
  case state
  when "void" then 1
  end
  %w[void].include?(state)
end
