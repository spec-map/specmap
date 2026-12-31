module SourceContext
  def self.capture
    project_frames.to_h { |path| [path, File.foreach(path).first(1)] }
  end

  def self.project_frames
    caller_locations(2).filter_map(&:absolute_path).uniq.select { |path| path.start_with?(Rails.root.to_s) }
  end
end
