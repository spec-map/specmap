module Shelves
  class ExportLink
    def self.for(shelf_id) = Rails.application.routes.url_helpers.export_api_shelf_path(shelf_id)
  end
end
