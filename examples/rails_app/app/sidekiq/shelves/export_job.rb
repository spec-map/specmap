module Shelves
  class ExportJob
    include Sidekiq::Job

    def perform(shelf_id)
      Shelves::Export.new(Shelf.find(shelf_id)).call
    end
  end
end
