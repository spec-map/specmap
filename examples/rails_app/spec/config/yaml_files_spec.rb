# Glob-based: iterates every config/*.yml. Adding or editing any YAML file can
# change this spec's result, but only files it opens are traced, so a *new*
# file is invisible to the map. Mark as mandatory.
RSpec.describe "config yaml files" do
  Dir[Rails.root.join("config/*.yml")].each do |path|
    it "#{File.basename(path)} parses" do
      expect { YAML.safe_load_file(path, aliases: true) }.not_to raise_error
    end
  end
end
