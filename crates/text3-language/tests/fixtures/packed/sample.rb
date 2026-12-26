# frozen_string_literal: true
# Heredocs and percent literals use the external scanner.
module Billing
  class Invoice < Struct.new(:id, :lines)
    include Comparable
    def total
      lines.sum { |l| l[:qty] * l[:price] }
    end

    def to_s
      <<~TEXT
        Invoice #{id}
          total: #{format('%.2f', total)}
      TEXT
    end

    def raw
      <<-'RAW'.strip + <<~OTHER
      not #{interpolated}
      RAW
        second #{id}
      OTHER
    end

    def words = %w[a b c].map(&:upcase) + %i[x y]
  end
end
puts Billing::Invoice.new(1, [{ qty: 2, price: 3.5 }]).to_s if __FILE__ == $0
case x when /re(g)ex/i then :ok else nil end
