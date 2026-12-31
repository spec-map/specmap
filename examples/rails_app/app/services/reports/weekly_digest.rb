module Reports
  class WeeklyDigest
    attr_reader :format, :entries

    def initialize(format:, entries:)
      @format = format
      @entries = entries
    end

    def body = format == "rich" ? RichFormatter.render(entries) : entries.join("\n")
  end
end
