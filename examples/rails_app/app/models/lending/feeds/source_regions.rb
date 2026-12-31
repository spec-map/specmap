module Lending
  module Feeds
    module SourceRegions
      def self.for(supplier)
        @countries ||= {}
        @countries[supplier] ||= lists.fetch(supplier).valid_regions.map(&:upcase).freeze
      end

      def self.lists = { "atlas" => RegionLists::Atlas }
    end
  end
end
