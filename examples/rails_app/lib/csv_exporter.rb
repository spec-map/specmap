require "csv"

class CsvExporter
  def initialize(headers:, rows:)
    @headers = headers
    @rows = rows
  end

  def call
    CSV.generate do |csv|
      csv << @headers
      @rows.each { |row| csv << @headers.map { |h| row[h] } }
    end
  end
end
