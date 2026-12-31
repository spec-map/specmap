# Glob-based: adding a policy file changes this spec's result without any
# previously traced file changing, so the selector must always run it.
RSpec.describe "policy spec coverage" do
  Dir[Rails.root.join("app/policies/*_policy.rb")].each do |path|
    name = File.basename(path, ".rb")
    next if name == "application_policy"

    it "#{name} has a spec" do
      expect(File).to exist(Rails.root.join("spec/policies/#{name}_spec.rb"))
    end
  end
end
