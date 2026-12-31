require "unit_table"

module DistanceFormatter
  def self.metres(amount, unit) = amount * UnitTable::METRES.fetch(unit)
end
