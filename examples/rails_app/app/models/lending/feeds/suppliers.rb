module Lending
  module Feeds
    module Suppliers
      REGISTRY = [SupplierRegistry::OnlineSupplier, SupplierRegistry::BulkSupplier].freeze
      BULK_KEYS = REGISTRY.select(&:bulk?).map(&:key).freeze
    end
  end
end
