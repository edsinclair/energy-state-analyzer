require "json"
require_relative "ledger"

# clean — limitation: a required file binds no names, so calls are not traced to it
def export(a)
  Ledger.open(a)
  Ledger.read(a)
  Ledger.close(a)
end
