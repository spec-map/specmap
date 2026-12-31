module Lending
  class QuotaEstimate
    def self.feeds(supplier, holds) = holds * Feeds::SourceRegions.for(supplier).size
  end
end
