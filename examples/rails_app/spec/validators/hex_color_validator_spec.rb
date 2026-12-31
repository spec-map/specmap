RSpec.describe HexColorValidator do
  let(:model) do
    Class.new do
      include ActiveModel::Validations
      attr_accessor :color
      validates :color, hex_color: true
      def self.name = "Dummy"
    end
  end

  it "accepts #rrggbb only" do
    expect(model.new.tap { |m| m.color = "#00ff00" }).to be_valid
    expect(model.new.tap { |m| m.color = "00ff00" }).not_to be_valid
  end
end
