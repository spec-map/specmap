RSpec.describe "work done in a forked child" do
  it "sums in a child process that leaves with exit!" do
    reader, writer = IO.pipe
    pid = fork do
      reader.close
      writer.write(ForkedTally.sum([1, 2, 3]).to_s)
      writer.close
      exit!(0)
    end
    writer.close
    Process.wait(pid)
    expect(reader.read).to eq("6")
  end
end
