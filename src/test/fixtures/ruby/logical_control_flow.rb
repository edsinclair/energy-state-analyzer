# flagged logical-control-flow — the value is dropped
def dropped(user)
  user.valid? && user.touch
  user.save
end

# clean — a guard that leaves is how Ruby writes it
def guarded(user)
  user.valid? or raise(ArgumentError)
  user.active? || return
  user.save
end

# clean — the value is returned or kept
def kept(user)
  ok = user && user.valid?
  ok || user.new_record?
end
