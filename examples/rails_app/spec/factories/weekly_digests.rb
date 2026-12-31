FactoryBot.define do
  factory :weekly_digest, class: "Reports::WeeklyDigest" do
    skip_create

    format { ENV.fetch("EXAMPLE_REPORT_FORMAT", "plain") }
    entries { ["shelf published", "member invited"] }

    initialize_with { new(format:, entries:) }
  end
end
