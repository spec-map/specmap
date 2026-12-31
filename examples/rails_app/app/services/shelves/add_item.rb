module Shelves
  class AddItem
    def initialize(shelf:, data:)
      @shelf = shelf
      @data = data
    end

    def call = @shelf.rows.create!(data: @data)
  end
end
