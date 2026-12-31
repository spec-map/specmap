module Shelves
  class Export
    def initialize(shelf) = @shelf = shelf

    def call
      rows = @shelf.rows.order(:id).map(&:data)
      headers = rows.flat_map(&:keys).uniq.sort
      CsvExporter.new(headers: headers, rows: rows).call
    end
  end
end
