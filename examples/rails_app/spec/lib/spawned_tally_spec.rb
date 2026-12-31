RSpec.describe "work done in a Ruby process the spec starts" do
  it "sums in a process that boots the app from the command line" do
    command = [RbConfig.ruby, "-r", Rails.root.join("config/environment").to_s, "-e", "print SpawnedTally.sum([1, 2, 3])"]
    expect(IO.popen(command, &:read)).to eq("6")
  end
end
