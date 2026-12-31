module PlanLimits
  def self.max_rows
    YAML.safe_load(File.read(Rails.root.join("config/plan_limits.yml"))).fetch("max_rows")
  end
end
