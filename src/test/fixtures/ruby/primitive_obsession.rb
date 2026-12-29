# flagged primitive-obsession — one variable against a set of strings
def stringly(mode)
  return 1 if mode == "fast"
  return 2 if mode == "slow"
  return 3 if mode == "auto"
end

# clean — symbols are a closed set already
def symbolic(mode)
  return 1 if mode == :fast
  return 2 if mode == :slow
  return 3 if mode == :auto
end

# clean — limitation: Ruby states no types, so a boolean flag parameter is not seen
def flagged_off(record, force = false)
  record.save if force
end
