# flagged opaque-boolean — a bare positional boolean
def positional(record)
  save(record, true)
end

# clean — labelled, or the only argument
def labelled(record)
  save(record, validate: false)
  enable(true)
end
