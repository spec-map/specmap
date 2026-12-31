require "unit_table"

module SpeedFormatter
  def self.metres_per_hour(amount, unit) = amount * UnitTable::METRES.fetch(unit)
end
