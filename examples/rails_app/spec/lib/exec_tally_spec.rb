RSpec.describe "work done in a forked child that then execs" do
  it "sums in a child process that replaces itself with another program" do
    reader, writer = IO.pipe
    pid = fork do
      reader.close
      writer.write(ExecTally.sum([1, 2, 3]).to_s)
      writer.close
      exec("true")
    end
    writer.close
    Process.wait(pid)
    expect(reader.read).to eq("6")
  end
end
