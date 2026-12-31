require "rails_helper"

RSpec.describe "fixture user, second reader", type: :model do
  fixtures :users

  it "reads the user from the fixture file" do
    expect(users(:ada).email).to eq("fixture-ada@example.test")
  end
end
