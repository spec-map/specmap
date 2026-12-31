class RuleCompiler
  RULES_FILE = Rails.root.join("config/rules/discount.rules").to_s

  def self.discount(total)
    rules = Module.new
    rules.module_eval(File.new(RULES_FILE).read, RULES_FILE, 1)
    rules.apply(total)
  end
end
