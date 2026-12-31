module LocalOverrides
  PATH = Rails.root.join("config/local/overrides.yml")

  def self.settings
    PATH.exist? ? YAML.safe_load_file(PATH) || {} : {}
  end
end
