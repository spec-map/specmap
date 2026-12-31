RSpec.describe ApiSuppliers::FeedClient do
  it "parses the score" do
    stub_request(:post, "https://llm.example.test/v1/score").to_return(body: { score: 0.3 }.to_json)
    expect(described_class.new.score("hi")).to eq(0.3)
  end
end
