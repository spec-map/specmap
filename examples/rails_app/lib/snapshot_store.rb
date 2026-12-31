module SnapshotStore
  DIRECTORY = Rails.root.join("storage/snapshots")

  def self.save(name, body)
    FileUtils.mkdir_p(DIRECTORY)
    File.write(path(name), body) unless stored?(name)
    path(name)
  end

  def self.load(name) = File.read(path(name))

  def self.stored?(name) = File.exist?(path(name))

  def self.path(name) = DIRECTORY.join("#{name}.txt")
end
