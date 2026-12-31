module ReportHelpers
  def weekly_report_title(library_name)
    Reports::WeeklyTitle.for(library_name)
  end
end

RSpec.configure do |config|
  config.include ReportHelpers
end
