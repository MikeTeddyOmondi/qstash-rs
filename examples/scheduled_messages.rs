// examples/scheduled_messages.rs
use qstash::{Destination, QStashClient, Result};
use serde::Serialize;
use std::env;

#[derive(Serialize)]
struct ScheduledTask {
    task_name: String,
    scheduled_at: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let token = env::var("QSTASH_TOKEN").expect("QSTASH_TOKEN env var is required");

    // let client = QStashClient::new(token);
    let client = QStashClient::with_base_url(token, "http://localhost:8080/v2");

    let task = ScheduledTask {
        task_name: "Daily Report".to_string(),
        scheduled_at: chrono::Utc::now().to_rfc3339(),
    };

    // Create a daily schedule
    let schedule_response = client
        .schedule()
        .create(
            &Destination::Url("https://api.example.com/daily-report".to_string()),
            "0 9 * * *", // Daily at 9 AM
            Some(&task),
        )
        .await?;

    println!(
        "Schedule created with ID: {}",
        schedule_response.schedule_id
    );

    // Using builder for more complex scheduling
    let schedule_response = client
        .schedule()
        .builder()
        .url("https://api.example.com/weekly-summary")
        .weekly() // Predefined cron for weekly
        .json_body(&task)
        .retries(5)
        .callback("https://api.example.com/schedule-callback")
        .create()
        .await?;

    println!("Weekly schedule created: {}", schedule_response.schedule_id);

    // Custom cron expression with hourly execution
    client
        .schedule()
        .builder()
        .url("https://api.example.com/health-check")
        .cron("0 * * * *") // Every hour
        .text_body("health check ping")
        .create()
        .await?;

    // List all schedules
    let schedules = client.schedule().list().await?;
    println!("Found {} schedules:", schedules.len());
    for schedule in schedules {
        println!(
            "  ID: {}, Cron: {}, Destination: {}",
            schedule.schedule_id, schedule.cron, schedule.destination
        );
    }

    // Get specific schedule details
    if let Some(schedule) = client.schedule().list().await?.first() {
        let details = client.schedule().get(&schedule.schedule_id).await?;
        println!("Schedule details: {:?}", details);

        // Delete the schedule
        client.schedule().delete(&schedule.schedule_id).await?;
        println!("Schedule deleted");
    }

    Ok(())
}
