module Shelves
  class ItemsPreloader
    def initialize(shelves) = @shelves = shelves

    def counts = ShelfItem.where(shelf_id: @shelves.map(&:id)).group(:shelf_id).count
  end
end
