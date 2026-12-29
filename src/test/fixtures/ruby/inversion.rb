# clean — guards already
def guarded(user)
  return unless user
  return unless user.active?

  deliver(user)
end

# flagged inversion — nested conditions around the work
def nested(user)
  if user
    if user.active?
      prepare(user)
      deliver(user)
    end
  end
end

# flagged inversion — unless reads the same way
def negated(user)
  unless user.nil?
    unless user.locked?
      prepare(user)
      deliver(user)
    end
  end
end
