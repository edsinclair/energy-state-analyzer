# flagged match-opportunity — one value against literals
def chain(kind)
  if kind == "a"
    first
  elsif kind == "b"
    second
  elsif kind == "c"
    third
  end
end

# clean — different values
def mixed(kind, other)
  if kind == 1
    first
  elsif other == 2
    second
  elsif kind == 3
    third
  end
end
