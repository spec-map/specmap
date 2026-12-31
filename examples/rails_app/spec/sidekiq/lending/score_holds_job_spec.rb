RSpec.describe Lending::ScoreHoldsJob do
  it "scores unscored holds only" do
    stub_request(:post, "https://llm.example.test/v1/score").to_return(body: { score: 0.5 }.to_json)
    library = create(:library)
    unscored = create(:lending_hold, library: library)
    scored = create(:lending_hold, library: library, score: 0.9)

    described_class.new.perform(library.id)

    expect(unscored.reload.score).to eq(0.5)
    expect(scored.reload.score).to eq(0.9)
  end
end
