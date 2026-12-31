RSpec.describe Reports::ScheduleDigest do
  before { Sidekiq::Queues.clear_all }

  it "queues one job on the reports queue" do
    described_class.call(7)
    expect(Sidekiq::Queues["reports"].map { |job| job["args"] }).to eq([[7]])
  end
end
