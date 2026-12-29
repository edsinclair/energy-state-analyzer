# clean — a namespace around classes, singleton methods, and lambdas
module Billing
  class Invoice < Base
    def self.build = new

    class << self
      def parse(text)
        new(text)
      end
    end

    TOTAL = ->(lines) { lines.sum }
  end
end
