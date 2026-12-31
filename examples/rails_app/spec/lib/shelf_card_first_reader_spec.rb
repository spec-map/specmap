RSpec.describe "shelf card, first reader" do
  it "renders only the declared fields" do
    expect(ShelfCard.render(name: "Roadmap", secret: "x")).to eq(name: "Roadmap")
  end
end
