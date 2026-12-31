module Lending
  class HoldChannel
    BULK_KEYS = Feeds::Suppliers::BULK_KEYS

    def self.bulk?(key) = BULK_KEYS.include?(key)
  end
end
