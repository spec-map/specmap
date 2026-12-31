module Reports
  class RichFormatter
    def self.render(entries) = entries.map { |entry| "* #{entry}" }.join("\n")
  end
end
