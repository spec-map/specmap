module Search
  module Reindex
    def self.batches(total, size) = (total.to_f / size).ceil
  end
end
