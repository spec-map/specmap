RSpec.describe Reports::ScheduleDigestLater do
  before { Sidekiq::Queues.clear_all }

  it "queues one job for later on the reports queue" do
    described_class.call(8)
    expect(Sidekiq::Queues["reports"].first).to include("args" => [8], "at" => a_kind_of(Float))
  end
end
