# clean — a directive naming the rule silences its line
def silenced(record)
  save(record, true) # esa-ignore: opaque-boolean
end
