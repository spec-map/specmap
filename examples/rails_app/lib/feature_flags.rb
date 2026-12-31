module FeatureFlags
  FLAGS = YAML.load_file(Rails.root.join("config/feature_flags.yml")).freeze

  def self.enabled?(name) = FLAGS.fetch(name.to_s, false)
end
