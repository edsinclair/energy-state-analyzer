# flagged type-dispatch — a case on the program's own classes
def by_class(shape)
  case shape
  when Circle then 1
  when Square then 2
  end
end

# flagged type-dispatch — a type code
def by_code(event)
  case event.kind
  when :open then 1
  when :close then 2
  end
end

# clean — core classes cannot be given methods of their own
def by_core(value)
  case value
  when Hash then 1
  when Array then 2
  end
end
