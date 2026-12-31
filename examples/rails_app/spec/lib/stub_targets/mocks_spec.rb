RSpec.describe "StubTargets, only stubbed by a second spec" do
  it "allows a class method" do
    allow(StubTargets::Allowed).to receive(:rate).and_return(3)
    expect(StubTargets::Allowed.rate).to eq(3)
  end

  it "expects a class method" do
    expect(StubTargets::Expected).to receive(:rate).and_return(4)
    expect(StubTargets::Expected.rate).to eq(4)
  end

  it "builds an instance double" do
    expect(instance_double(StubTargets::InstanceDoubled, rate: 5).rate).to eq(5)
  end

  it "builds a class double" do
    expect(class_double(StubTargets::ClassDoubled, rate: 6).rate).to eq(6)
  end

  it "stubs any instance" do
    allow_any_instance_of(StubTargets::AnyInstanced).to receive(:rate).and_return(7)
    expect(StubTargets::AnyInstanced.instance_method(:rate).arity).to eq(-1)
  end

  it "stubs an object that was built before the spec" do
    allow(StubTargets::Holder::INSTANCE).to receive(:rate).and_return(8)
    expect(StubTargets::Holder::INSTANCE.rate).to eq(8)
  end
end
