# clean — a few decisions
def few(a, b)
  return 1 if a
  b ? 2 : 3
end

# flagged complexity — every kind of decision counts
def many(a, b)
  a += 1 if b
  a -= 1 unless b
  a += 1 while a < 3
  a -= 1 until a < 1
  for i in b
    a += i
  end
  a = b && a
  a = b || a
  a = b ? 1 : a
  begin
    a.save
  rescue IOError
    a = nil
  end
  a.close rescue nil
  if a then 1 elsif b then 2 else 3 end
end

# clean — a flat case is one decision
def flat_case(a)
  case a
  when 1 then "a"
  when 2 then "b"
  when 3 then "c"
  when 4 then "d"
  when 5 then "e"
  when 6 then "f"
  when 7 then "g"
  when 8 then "h"
  when 9 then "i"
  when 10 then "j"
  when 11 then "k"
  end
end
