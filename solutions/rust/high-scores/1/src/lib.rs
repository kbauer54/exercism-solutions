#[derive(Debug)]
pub struct HighScores {
    scores: Vec<u32>,
}

impl HighScores {
    pub fn new(scores: &[u32]) -> Self {
        // Convert the scores list to an owned Vector
        let owned_scores: Vec<u32> = scores.to_vec();

        // We return a HighScores object with our vector as the scores
        Self {
            scores: owned_scores,
        }
    }

    pub fn scores(&self) -> &[u32] {
        // We reference our current instance and get the scores
        &self.scores
    }

    pub fn latest(&self) -> Option<u32> {
        // We grab scores from our instance, get the last in the list
        // then convert it from a Option<&u32> to a Option<u32> with "copied()"
        self.scores.last().copied()
    }

    pub fn personal_best(&self) -> Option<u32> {
        self.scores.iter().max().copied()
    }

    pub fn personal_top_three(&self) -> Vec<u32> {
        let mut scores_copy = self.scores.clone();
        scores_copy.sort();
        scores_copy.reverse();
        scores_copy.truncate(3);
        scores_copy
    }
}
