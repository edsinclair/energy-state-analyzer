# clean — limitation: a check that returns nothing is not reported in Ruby
def validate_email(value)
  raise ArgumentError unless value.include?("@")
end
