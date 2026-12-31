RSpec.describe "StubTargets, loaded by a first spec" do
  it "runs the real methods" do
    targets = [
      StubTargets::Allowed, StubTargets::Expected, StubTargets::InstanceDoubled,
      StubTargets::ClassDoubled, StubTargets::AnyInstanced
    ]
    expect(targets.map(&:rate)).to all(eq(1.5))
    expect(StubTargets::Holder::INSTANCE.rate).to eq(2.5)
  end
end
