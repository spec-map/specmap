RSpec.describe Lending::ScoreHold do
  it "stores the score returned by the LLM supplier" do
    stub_request(:post, "https://llm.example.test/v1/score").to_return(body: { score: 0.8 }.to_json)
    hold = create(:lending_hold)

    described_class.new(hold).call

    expect(hold.reload.score).to eq(0.8)
  end
end
