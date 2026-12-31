require Rails.root.join("config/release_flags").to_s

Rails.application.config.x.release_flag_descriptions = ReleaseFlags::DESCRIPTIONS
